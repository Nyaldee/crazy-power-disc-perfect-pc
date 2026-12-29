// Proxy d3d9.dll (32 bits) pour DÉCODER les sprites de Crazy Power Disc Perfect
// depuis le jeu qui tourne — PAS une imitation à l'œil : on lit les vraies UV.
//
// Le jeu (PE32 x86) importe d3d9.dll uniquement via Direct3DCreate9. En posant
// CETTE dll à côté de l'exe, le chargeur Windows la prend avant System32, et le
// jeu appelle notre code. On forwarde tout vers le vrai d3d9 (System32), et on
// PATCHE quelques entrées de vtable (CreateDevice sur IDirect3D9 ; SetTexture,
// CreateTexture, Present et les Draw* sur le device) pour journaliser, à chaque
// dessin de sprite : la texture liée (+ son n° de création = l'atlas chargé),
// la taille de la texture, et les UV + position écran des sommets → le rect de
// l'atlas réellement utilisé pour cette frame.
//
// Rien n'est « vaincu » : le jeu de 2006 n'a aucun code contre un mécanisme de
// chargement DLL aussi fondamental. On ne modifie jamais le comportement du
// jeu (on appelle toujours l'original), on observe seulement.
//
// Compilation (MinGW 32 bits) : voir build.bat. À déposer à côté de l'exe.
// Sortie : d3d9proxy.log à côté de la dll.

#include <windows.h>
#include <stdio.h>
#include <string.h>

// ---- Indices de vtable COM (ordre fixe de l'ABI Direct3D 9) ----
#define ID3D9_CreateDevice        16   // IDirect3D9
#define DEV_Present               17
#define DEV_CreateTexture         23
#define DEV_SetTexture            65
#define DEV_DrawPrimitive         81
#define DEV_DrawIndexedPrimitive  82
#define DEV_DrawPrimitiveUP       83
#define DEV_DrawIndexedPrimitiveUP 84
#define DEV_SetFVF                89
#define DEV_SetStreamSource       100
#define TEX_GetLevelDesc          17   // IDirect3DTexture9
#define TEX_LockRect              19
#define TEX_UnlockRect            20
#define VB_Lock                   11   // IDirect3DVertexBuffer9
#define VB_Unlock                 12
#define VB_GetDesc                13

// ---- Signatures (toutes __stdcall = WINAPI) ----
typedef void*   (WINAPI *Direct3DCreate9_t)(UINT);
typedef HRESULT (WINAPI *CreateDevice_t)(void*, UINT, int, HWND, DWORD, void*, void**);
typedef HRESULT (WINAPI *Present_t)(void*, const void*, const void*, HWND, const void*);
typedef HRESULT (WINAPI *SetTexture_t)(void*, DWORD, void*);
typedef HRESULT (WINAPI *CreateTexture_t)(void*, UINT, UINT, UINT, DWORD, int, int, void**, void*);
typedef HRESULT (WINAPI *SetFVF_t)(void*, DWORD);
typedef HRESULT (WINAPI *DrawPrimitive_t)(void*, int, UINT, UINT);
typedef HRESULT (WINAPI *DrawIndexedPrimitive_t)(void*, int, INT, UINT, UINT, UINT, UINT);
typedef HRESULT (WINAPI *DrawPrimitiveUP_t)(void*, int, UINT, const void*, UINT);
typedef HRESULT (WINAPI *DrawIndexedPrimitiveUP_t)(void*, int, UINT, UINT, UINT, const void*, int, const void*, UINT);
typedef HRESULT (WINAPI *GetLevelDesc_t)(void*, UINT, void*);
typedef HRESULT (WINAPI *SetStreamSource_t)(void*, UINT, void*, UINT, UINT);
typedef HRESULT (WINAPI *VBLock_t)(void*, UINT, UINT, void**, DWORD);
typedef HRESULT (WINAPI *VBUnlock_t)(void*);
typedef HRESULT (WINAPI *VBGetDesc_t)(void*, void*);
typedef HRESULT (WINAPI *TexLockRect_t)(void*, UINT, void*, const void*, DWORD);
typedef HRESULT (WINAPI *TexUnlockRect_t)(void*, UINT);

// D3DLOCKED_RECT : Pitch (octets/ligne) à +0, pBits à +4.
typedef struct { INT pitch; void* bits; } LockedRect;
// D3DSURFACE_DESC : Width à +24, Height à +28.
typedef struct { DWORD f[6]; UINT w, h; } SurfDesc;
// D3DVERTEXBUFFER_DESC : Size (octets) à +16.
typedef struct { DWORD fmt, type, usage, pool; UINT size; DWORD fvf; } VBDesc;

// ---- Originaux sauvegardés ----
static Direct3DCreate9_t   r_Create;
static CreateDevice_t      o_CreateDevice;
static Present_t           o_Present;
static SetTexture_t        o_SetTexture;
static CreateTexture_t     o_CreateTexture;
static SetFVF_t            o_SetFVF;
static DrawPrimitive_t     o_DrawPrimitive;
static DrawIndexedPrimitive_t o_DrawIndexedPrimitive;
static DrawPrimitiveUP_t   o_DrawPrimitiveUP;
static DrawIndexedPrimitiveUP_t o_DrawIndexedPrimitiveUP;
static SetStreamSource_t   o_SetStreamSource;

// ---- État observé ----
static void*  g_tex[8];          // texture liée par étage (SetTexture)
static DWORD  g_fvf;
static int    g_frame;
static FILE*  g_log;
static HINSTANCE g_self;          // notre propre module (pour le chemin du log)
static void*  g_vb;              // vertex buffer du stream 0 (SetStreamSource)
static UINT   g_vb_offset;       // décalage en octets du stream 0
static UINT   g_vb_stride;       // pas (taille d'un sommet) du stream 0

// Les VB de sprites sont souvent WRITEONLY : on ne peut PAS les reverrouiller en
// lecture. On hooke donc Lock/Unlock du VB et on COPIE ce que le jeu y écrit
// (le pointeur rendu par Lock est toujours lisible), pour relire au moment du
// draw. Les VB partagent une vtable → un seul patch couvre tous les buffers.
static VBLock_t   o_VBLock;
static VBUnlock_t o_VBUnlock;
static int    g_vb_hooked;
static void*  g_lk_vb;           // VB en cours de verrou
static void*  g_lk_ptr;          // pointeur rendu par Lock
static UINT   g_lk_off;          // décalage verrouillé
static UINT   g_lk_len;          // nb d'octets réellement verrouillés
static unsigned char g_vbcopy[262144]; // copie du contenu écrit
static void*  g_vbcopy_owner;    // à quel VB appartient la copie
static UINT   g_vbcopy_base;     // décalage (dans le VB) du début de la copie
static UINT   g_vbcopy_len;      // octets valides dans la copie

// Carte texptr -> (n° de création, WxH). Peu de textures -> recherche linéaire.
#define MAXTEX 256
static struct { void* p; int idx; UINT w, h; int dumped; } g_texmap[MAXTEX];
static int g_texn;
static char g_dir[MAX_PATH];     // dossier de sortie (log + dumps de textures)

static int tex_find(void* p) {
    for (int i = 0; i < g_texn; i++) if (g_texmap[i].p == p) return i;
    return -1;
}

// Pour PERCER LE MUR VTABLE : on agrège les adresses de retour des DrawPrimitive
// qui dessinent un atlas de perso (texture 1024×1024), avec la texture la plus
// liée. La fonction de dessin du corps = l'adresse de retour dominante → un
// DecompileAt dessus donne la projection + l'indexation des frames EN CLAIR.
static void* g_exe_base;
#define MAXRA 1024
static struct { void* ra; int tex; int count; } g_ra[MAXRA];
static int g_ran;
static void note_ra(void* ra, int tex) {
    for (int i = 0; i < g_ran; i++) {
        if (g_ra[i].ra == ra && g_ra[i].tex == tex) { g_ra[i].count++; return; }
    }
    if (g_ran < MAXRA) { g_ra[g_ran].ra = ra; g_ra[g_ran].tex = tex; g_ra[g_ran].count = 1; g_ran++; }
}

static int g_hooked_dev; // patch de la vtable device : une seule fois

static void plog(const char* fmt, ...) {
    if (!g_log) return;
    va_list ap; va_start(ap, fmt);
    vfprintf(g_log, fmt, ap);
    va_end(ap);
    fflush(g_log);
}

// Écrit un BMP 32 bits (BGRA) depuis des pixels A8R8G8B8 (même ordre d'octets).
static void write_bmp(const char* path, const unsigned char* bits, int pitch,
                      int w, int h) {
    FILE* f = fopen(path, "wb");
    if (!f) return;
    int rowsize = w * 4;
    int imgsize = rowsize * h;
    unsigned char bfh[14] = {0}, bih[40] = {0};
    bfh[0] = 'B'; bfh[1] = 'M';
    *(int*)(bfh + 2) = 54 + imgsize;
    *(int*)(bfh + 10) = 54;
    *(int*)(bih + 0) = 40;
    *(int*)(bih + 4) = w;
    *(int*)(bih + 8) = h;            // h>0 : lignes de bas en haut
    *(short*)(bih + 12) = 1;
    *(short*)(bih + 14) = 32;
    *(int*)(bih + 20) = imgsize;
    fwrite(bfh, 1, 14, f);
    fwrite(bih, 1, 40, f);
    for (int y = h - 1; y >= 0; y--)
        fwrite(bits + (size_t)y * pitch, 1, rowsize, f);
    fclose(f);
}

// Dumpe une texture (niveau 0) en BMP, une seule fois, pour l'identifier par
// son CONTENU (le n° de création n'est pas stable d'un lancer à l'autre).
static void dump_texture(void* tex, int idx, UINT w, UINT h) {
    if (!tex || w < 64 || h < 64) return; // on ignore les toutes petites
    void** vt = *(void***)tex;
    TexLockRect_t lock = (TexLockRect_t)vt[TEX_LockRect];
    TexUnlockRect_t unlock = (TexUnlockRect_t)vt[TEX_UnlockRect];
    LockedRect lr;
    lr.bits = NULL;
    if (lock(tex, 0, &lr, NULL, 0x10 /* READONLY */) == 0 && lr.bits) {
        char path[MAX_PATH];
        wsprintfA(path, "%s\\tex_%03d_%ux%u.bmp", g_dir, idx, w, h);
        write_bmp(path, (const unsigned char*)lr.bits, lr.pitch, (int)w, (int)h);
        unlock(tex, 0);
        plog("DUMP tex#%d -> tex_%03d_%ux%u.bmp\n", idx, idx, w, h);
    }
}

// Patche une entrée de vtable (toutes les instances partagent la vtable).
static void* hook_slot(void* obj, int index, void* hook) {
    void** vt = *(void***)obj;
    DWORD old;
    VirtualProtect(&vt[index], sizeof(void*), PAGE_EXECUTE_READWRITE, &old);
    void* orig = vt[index];
    vt[index] = hook;
    VirtualProtect(&vt[index], sizeof(void*), old, &old);
    return orig;
}

// Nombre de sommets d'un appel de dessin selon le type de primitive.
static UINT nverts(int ptype, UINT prim) {
    switch (ptype) {
        case 1: return prim;        // POINTLIST
        case 2: return prim * 2;    // LINELIST
        case 3: return prim + 1;    // LINESTRIP
        case 4: return prim * 3;    // TRIANGLELIST
        case 5: return prim + 2;    // TRIANGLESTRIP
        case 6: return prim + 2;    // TRIANGLEFAN
        default: return 0;
    }
}

// Journalise un dessin de sprite à partir de `nv` sommets contigus.
// Convention sprite classique (XYZRHW|...|TEX1) : x,y = 2 premiers floats ;
// u,v = 2 derniers floats du sommet (TEX1 en dernier dans l'ordre FVF).
// `tag` = UP (sommets inline) ou DP (lus dans le vertex buffer).
static void log_verts(const char* tag, UINT prim, const void* base,
                      UINT stride, UINT nv) {
    void* tex = g_tex[0];
    if (!tex || stride < 20 || !base || nv == 0 || nv > 64) return;
    float x0 = 1e30f, y0 = 1e30f, x1 = -1e30f, y1 = -1e30f;
    float u0 = 1e30f, v0 = 1e30f, u1 = -1e30f, v1 = -1e30f;
    const unsigned char* b = (const unsigned char*)base;
    for (UINT i = 0; i < nv; i++) {
        const unsigned char* vtx = b + (size_t)i * stride;
        float x = *(const float*)(vtx + 0);
        float y = *(const float*)(vtx + 4);
        float u = *(const float*)(vtx + stride - 8);
        float v = *(const float*)(vtx + stride - 4);
        if (x < x0) x0 = x;
        if (x > x1) x1 = x;
        if (y < y0) y0 = y;
        if (y > y1) y1 = y;
        if (u < u0) u0 = u;
        if (u > u1) u1 = u;
        if (v < v0) v0 = v;
        if (v > v1) v1 = v;
    }
    // Couleur DIFFUSE du 1er sommet (offset 16 pour XYZRHW+DIFFUSE+TEX1) : son
    // alpha distingue le corps vif (0xff) des fantômes de traînée (alpha < 0xff).
    DWORD col = (stride >= 28) ? *(const DWORD*)(b + 16) : 0xffffffff;
    int ti = tex_find(tex);
    UINT tw = (ti >= 0) ? g_texmap[ti].w : 0;
    UINT th = (ti >= 0) ? g_texmap[ti].h : 0;
    int tidx = (ti >= 0) ? g_texmap[ti].idx : -1;
    // Rect en pixels de l'atlas = UV * taille de texture.
    plog("F%d %s tex#%d(%p %ux%u) prim=%u stride=%u fvf=0x%lx argb=%08lx "
         "screen=(%.1f,%.1f)-(%.1f,%.1f) uv=(%.4f,%.4f)-(%.4f,%.4f) "
         "px=(%.1f,%.1f)-(%.1f,%.1f)\n",
         g_frame, tag, tidx, tex, tw, th, prim, stride, (unsigned long)g_fvf,
         (unsigned long)col, x0, y0, x1, y1, u0, v0, u1, v1,
         u0 * tw, v0 * th, u1 * tw, v1 * th);
}

// ---- Hooks ----
static HRESULT WINAPI h_SetTexture(void* self, DWORD stage, void* tex) {
    if (stage < 8) g_tex[stage] = tex;
    // Au 1er bind d'une texture (donc remplie), on la dumpe en BMP pour pouvoir
    // l'identifier par son contenu, indépendamment du n° de création instable.
    if (tex) {
        int ti = tex_find(tex);
        if (ti >= 0 && !g_texmap[ti].dumped) {
            g_texmap[ti].dumped = 1;
            dump_texture(tex, g_texmap[ti].idx, g_texmap[ti].w, g_texmap[ti].h);
        }
    }
    return o_SetTexture(self, stage, tex);
}

static HRESULT WINAPI h_SetFVF(void* self, DWORD fvf) {
    g_fvf = fvf;
    return o_SetFVF(self, fvf);
}

// Verrou d'un VB : on note le pointeur rendu (ce que le jeu va écrire) et la
// taille verrouillée. size==0 = tout le buffer → on la lit via GetDesc.
static HRESULT WINAPI h_VBLock(void* self, UINT off, UINT size, void** pp, DWORD flags) {
    HRESULT hr = o_VBLock(self, off, size, pp, flags);
    if (hr == 0 && pp && *pp) {
        UINT len = size;
        if (len == 0) {
            void** vt = *(void***)self;
            VBGetDesc_t gd = (VBGetDesc_t)vt[VB_GetDesc];
            VBDesc d;
            memset(&d, 0, sizeof d);
            if (gd(self, &d) == 0 && d.size > off) len = d.size - off;
        }
        g_lk_vb = self; g_lk_ptr = *pp; g_lk_off = off; g_lk_len = len;
    }
    return hr;
}

// Déverrouillage : on copie ce que le jeu vient d'écrire (encore lisible ici),
// pour le relire au moment du draw même si le VB est WRITEONLY/DISCARD. On ne
// copie QUE la taille verrouillée (plafonnée au scratch) → jamais de lecture
// hors bornes.
static HRESULT WINAPI h_VBUnlock(void* self) {
    if (self == g_lk_vb && g_lk_ptr && g_lk_len > 0) {
        UINT n = g_lk_len;
        if (n > sizeof(g_vbcopy)) n = sizeof(g_vbcopy);
        memcpy(g_vbcopy, g_lk_ptr, n);
        g_vbcopy_owner = self;
        g_vbcopy_base = g_lk_off;
        g_vbcopy_len = n;
        g_lk_ptr = NULL;
    }
    return o_VBUnlock(self);
}

static HRESULT WINAPI h_SetStreamSource(void* self, UINT stream, void* vb,
                                        UINT offset, UINT stride) {
    if (stream == 0) { g_vb = vb; g_vb_offset = offset; g_vb_stride = stride; }
    // Au 1er VB vu, patche Lock/Unlock de sa vtable (partagée par tous les VB).
    if (vb && !g_vb_hooked) {
        g_vb_hooked = 1;
        o_VBLock   = (VBLock_t)   hook_slot(vb, VB_Lock, h_VBLock);
        o_VBUnlock = (VBUnlock_t) hook_slot(vb, VB_Unlock, h_VBUnlock);
        plog("VB %p : Lock/Unlock hookés\n", vb);
    }
    return o_SetStreamSource(self, stream, vb, offset, stride);
}

static HRESULT WINAPI h_CreateTexture(void* self, UINT w, UINT h, UINT levels,
                                      DWORD usage, int fmt, int pool,
                                      void** ppTex, void* shared) {
    HRESULT hr = o_CreateTexture(self, w, h, levels, usage, fmt, pool, ppTex, shared);
    if (hr == 0 && ppTex && *ppTex && g_texn < MAXTEX) {
        g_texmap[g_texn].p = *ppTex;
        g_texmap[g_texn].idx = g_texn;
        g_texmap[g_texn].w = w;
        g_texmap[g_texn].h = h;
        plog("CREATETEX #%d %p %ux%u fmt=%d\n", g_texn, *ppTex, w, h, fmt);
        g_texn++;
    }
    return hr;
}

static HRESULT WINAPI h_DrawPrimitiveUP(void* self, int ptype, UINT prim,
                                        const void* data, UINT stride) {
    log_verts("UP", prim, data, stride, nverts(ptype, prim));
    return o_DrawPrimitiveUP(self, ptype, prim, data, stride);
}

static HRESULT WINAPI h_DrawIndexedPrimitiveUP(void* self, int ptype, UINT minv,
                                               UINT numv, UINT prim, const void* idata,
                                               int ifmt, const void* vdata, UINT stride) {
    log_verts("IUP", prim, vdata, stride, numv); // sommets fournis inline
    return o_DrawIndexedPrimitiveUP(self, ptype, minv, numv, prim, idata, ifmt, vdata, stride);
}

// Dessins par vertex-buffer (ce que le jeu utilise) : on relit les sommets
// [start .. start+nv] dans la COPIE prise au déverrouillage du VB lié.
static HRESULT WINAPI h_DrawPrimitive(void* self, int ptype, UINT start, UINT prim) {
    // Mur vtable : note l'adresse de retour quand on dessine un atlas de perso
    // (1024×1024) → la fonction de dessin du corps = l'adresse dominante.
    if (g_tex[0]) {
        int ti0 = tex_find(g_tex[0]);
        if (ti0 >= 0 && g_texmap[ti0].w == 1024 && g_texmap[ti0].h == 1024) {
            note_ra(__builtin_return_address(0), g_texmap[ti0].idx);
        }
    }
    if (g_tex[0] && g_vb && g_vb == g_vbcopy_owner && g_vb_stride >= 20) {
        UINT nv = nverts(ptype, prim);
        // Position du 1er sommet du draw, relative au début de la copie.
        size_t want = (size_t)g_vb_offset + (size_t)start * g_vb_stride;
        if (nv > 0 && nv <= 64 && want >= g_vbcopy_base) {
            size_t rel = want - g_vbcopy_base;
            size_t need = rel + (size_t)nv * g_vb_stride;
            if (need <= g_vbcopy_len) {
                log_verts("DP", prim, g_vbcopy + rel, g_vb_stride, nv);
            }
        }
    }
    return o_DrawPrimitive(self, ptype, start, prim);
}

static HRESULT WINAPI h_DrawIndexedPrimitive(void* self, int ptype, INT base,
                                             UINT minv, UINT numv, UINT starti, UINT prim) {
    if (g_tex[0]) {
        int ti = tex_find(g_tex[0]);
        plog("F%d DIP(buffered) tex#%d ptype=%d numv=%u prim=%u\n",
             g_frame, (ti>=0)?g_texmap[ti].idx:-1, ptype, numv, prim);
    }
    return o_DrawIndexedPrimitive(self, ptype, base, minv, numv, starti, prim);
}

static HRESULT WINAPI h_Present(void* self, const void* a, const void* b, HWND c, const void* d) {
    g_frame++;
    return o_Present(self, a, b, c, d);
}

static HRESULT WINAPI h_CreateDevice(void* self, UINT adapter, int devtype, HWND hwnd,
                                     DWORD flags, void* pp, void** ppDev) {
    HRESULT hr = o_CreateDevice(self, adapter, devtype, hwnd, flags, pp, ppDev);
    if (hr == 0 && ppDev && *ppDev && !g_hooked_dev) {
        g_hooked_dev = 1;
        void* dev = *ppDev;
        o_Present                = (Present_t)                hook_slot(dev, DEV_Present, h_Present);
        o_CreateTexture          = (CreateTexture_t)          hook_slot(dev, DEV_CreateTexture, h_CreateTexture);
        o_SetTexture             = (SetTexture_t)             hook_slot(dev, DEV_SetTexture, h_SetTexture);
        o_SetFVF                 = (SetFVF_t)                 hook_slot(dev, DEV_SetFVF, h_SetFVF);
        o_DrawPrimitive          = (DrawPrimitive_t)          hook_slot(dev, DEV_DrawPrimitive, h_DrawPrimitive);
        o_DrawIndexedPrimitive   = (DrawIndexedPrimitive_t)   hook_slot(dev, DEV_DrawIndexedPrimitive, h_DrawIndexedPrimitive);
        o_SetStreamSource        = (SetStreamSource_t)        hook_slot(dev, DEV_SetStreamSource, h_SetStreamSource);
        o_DrawPrimitiveUP        = (DrawPrimitiveUP_t)        hook_slot(dev, DEV_DrawPrimitiveUP, h_DrawPrimitiveUP);
        o_DrawIndexedPrimitiveUP = (DrawIndexedPrimitiveUP_t) hook_slot(dev, DEV_DrawIndexedPrimitiveUP, h_DrawIndexedPrimitiveUP);
        plog("DEVICE %p : hooks posés (Present/CreateTexture/SetTexture/SetFVF/Draw*)\n", dev);
    }
    return hr;
}

// ---- Export unique : Direct3DCreate9 ----
void* WINAPI Direct3DCreate9(UINT sdk) {
    if (!r_Create) {
        char path[MAX_PATH];
        UINT n = GetSystemDirectoryA(path, MAX_PATH);
        lstrcpyA(path + n, "\\d3d9.dll");
        HMODULE real = LoadLibraryA(path);
        if (real) r_Create = (Direct3DCreate9_t)GetProcAddress(real, "Direct3DCreate9");
        if (!g_log) {
            char lp[MAX_PATH];
            GetModuleFileNameA(g_self, lp, MAX_PATH);
            char* s = lp; char* last = lp;
            while (*s) { if (*s == '\\' || *s == '/') last = s; s++; }
            *last = '\0';
            lstrcpyA(g_dir, lp);         // dossier de sortie (= celui de la dll)
            lstrcpyA(lp, g_dir);
            lstrcatA(lp, "\\d3d9proxy.log");
            g_log = fopen(lp, "w");
            plog("=== proxy d3d9 CPDP ===\nreal d3d9 = %s\n", path);
        }
    }
    if (!r_Create) return NULL;
    void* p = r_Create(sdk);
    if (p) {
        static int hooked_d3d;
        if (!hooked_d3d) {
            hooked_d3d = 1;
            o_CreateDevice = (CreateDevice_t)hook_slot(p, ID3D9_CreateDevice, h_CreateDevice);
            plog("IDirect3D9 %p : CreateDevice hooké\n", p);
        }
    }
    return p;
}

// Dump des adresses de retour (le mur vtable) : les callers des DrawPrimitive
// de corps, triés par fréquence, avec l'adresse STATIQUE (ImageBase 0x400000)
// pour Ghidra. La ligne au compte dominant sur un atlas de perso = la fonction
// de dessin du corps à décompiler.
static void dump_ra(void) {
    if (!g_exe_base) g_exe_base = GetModuleHandleA(NULL);
    plog("=== adresses de retour des DrawPrimitive de corps (exe_base=%p) ===\n", g_exe_base);
    for (int rank = 0; rank < 20; rank++) {
        int best = -1;
        for (int i = 0; i < g_ran; i++) {
            if (g_ra[i].count > 0 && (best < 0 || g_ra[i].count > g_ra[best].count)) best = i;
        }
        if (best < 0) break;
        unsigned long stat = (unsigned long)((char*)g_ra[best].ra - (char*)g_exe_base) + 0x400000;
        plog("RA %p  static=0x%lx  tex#%d  x%d\n",
             g_ra[best].ra, stat, g_ra[best].tex, g_ra[best].count);
        g_ra[best].count = 0;
    }
}

BOOL WINAPI DllMain(HINSTANCE h, DWORD reason, LPVOID r) {
    (void)r;
    if (reason == DLL_PROCESS_ATTACH) g_self = h;
    if (reason == DLL_PROCESS_DETACH && g_log) {
        dump_ra();
        fclose(g_log);
        g_log = NULL;
    }
    return TRUE;
}
