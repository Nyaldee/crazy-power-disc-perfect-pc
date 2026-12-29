/* Fait tourner la logique de match du jeu original hors du jeu.
 *
 * Charge CPDP.exe (patch 1.02) à son adresse 0x00400000 sans le lancer, puis
 * appelle ses fonctions de match sur un objet de match à nous. Le portage
 * (tests/original.rs) le pilote par l'entrée et la sortie standard, image par
 * image, et compare les deux. Rien n'est joué ni affiché : le dessin du jeu
 * tourne sur une fausse carte graphique, qui relève chaque sprite.
 *
 * Usage : oracle.exe <CPDP.exe>
 *
 * Commandes (octets, entiers de 4 octets petit-boutistes) :
 *   N sorte0 sorte1 stage graine niveau   un match neuf ; répond
 *   S arcade entrées[2][8]                une image ; répond
 *   P décalage valeur                     pose un mot de l'objet
 *   G adresse valeur                      pose un mot d'une donnée du jeu
 *   L                                     charge les feuilles du match ; répond
 *                                         leur nombre, puis (emplacement, nom)
 *   Z emplacement largeur hauteur         la taille d'une feuille
 *   D                                     dessine l'image ; répond le nombre de
 *                                         sprites, les sprites (Quad), la graine
 * Réponse des trois premières : l'objet (MATCH octets), les données DATA_FROM..DATA_TO, la graine
 * du rand(), le nombre d'obstacles et OBSTACLES obstacles de 0x34 octets.
 */
#include <fcntl.h>
#include <io.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <windows.h>

#define BASE 0x00400000u
#define IMAGE 0x504000
#define MATCH 0x21a90
#define DATA_FROM 0x008fe9e0u
#define DATA_TO 0x008feb20u
#define SEED (*(uint32_t *)0x008fd820u)
#define OBSTACLES 64

/* Les méthodes du jeu : `this`, puis zéro, un ou deux arguments. */
typedef void(__thiscall *Method)(void *);
typedef void(__thiscall *Method1)(void *, int32_t);
typedef void(__thiscall *MethodPtr)(void *, void *);

static uint8_t *image_file;
static IMAGE_NT_HEADERS32 *headers;
/* L'objet de match, suivi d'une marge, et les deux blocs d'entrées. */
static uint8_t *match;
static uint8_t input[2][0x98];
/* La secousse de l'écran, que le dessin ajoute aux positions. */
static float shake[3];

static void fail(const char *what)
{
    fprintf(stderr, "oracle : %s (%lu)\n", what, GetLastError());
    exit(2);
}

/* Copie les sections de l'exe à leur adresse ; `data_only` : la seule .data,
 * remise à son état de lancement. */
static void load_sections(int data_only)
{
    IMAGE_SECTION_HEADER *s = IMAGE_FIRST_SECTION(headers);
    for (int i = 0; i < headers->FileHeader.NumberOfSections; i++, s++) {
        if (data_only && memcmp(s->Name, ".data", 6) != 0)
            continue;
        uint8_t *at = (uint8_t *)(BASE + s->VirtualAddress);
        memset(at, 0, s->Misc.VirtualSize);
        DWORD size = s->SizeOfRawData < s->Misc.VirtualSize ? s->SizeOfRawData : s->Misc.VirtualSize;
        memcpy(at, image_file + s->PointerToRawData, size);
    }
}

/* Remplace une fonction du jeu par une des nôtres (même convention). */
static void replace(uint32_t address, void *with)
{
    uint8_t *code = (uint8_t *)address;
    code[0] = 0xe9;
    *(int32_t *)(code + 1) = (int32_t)((uint32_t)with - (address + 5));
}

/* Relie les fonctions de Windows que le dessin appelle : D3DX, compris dans
 * l'exe, pour choisir ses calculs selon le processeur, et l'horloge. */
static void bind_imports(void)
{
    IMAGE_IMPORT_DESCRIPTOR *d =
        (void *)(BASE + headers->OptionalHeader.DataDirectory[IMAGE_DIRECTORY_ENTRY_IMPORT].VirtualAddress);
    for (; d->Name; d++) {
        const char *name = (const char *)(BASE + d->Name);
        if (_stricmp(name, "KERNEL32.dll") && _stricmp(name, "ADVAPI32.dll") && _stricmp(name, "WINMM.dll"))
            continue;
        HMODULE library = LoadLibraryA(name);
        for (uint32_t *entry = (uint32_t *)(BASE + d->FirstThunk); *entry; entry++) {
            const char *function = *entry >> 31 ? (const char *)(*entry & 0xffff) : (const char *)(BASE + *entry + 2);
            *entry = (uint32_t)GetProcAddress(library, function);
        }
    }
}

static LONG WINAPI crashed(EXCEPTION_POINTERS *e)
{
    fprintf(stderr, "oracle : exception %08lx en %08lx (accès %08lx)\n", e->ExceptionRecord->ExceptionCode,
            e->ContextRecord->Eip, (DWORD)e->ExceptionRecord->ExceptionInformation[1]);
    uint32_t *stack = (uint32_t *)e->ContextRecord->Esp;
    uint32_t *base = ((NT_TIB *)NtCurrentTeb())->StackBase;
    for (int i = 0; i < 400 && stack + i < base; i++)
        if (stack[i] > BASE + 0x1000 && stack[i] < BASE + 0x4dc000)
            fprintf(stderr, " %08x", stack[i]);
    fprintf(stderr, "\n");
    fflush(stderr);
    ExitProcess(3);
}

/* Les images faites, et si l'une est en cours : le jeu boucle parfois sans fin
 * (une traînée au pas nul). Un garde l'arrête alors, et dit où. */
static volatile LONG images, running;

static DWORD WINAPI watch(void *thread)
{
    for (;;) {
        LONG before = images;
        Sleep(3000);
        if (running && images == before) {
            CONTEXT context = {.ContextFlags = CONTEXT_CONTROL};
            SuspendThread(thread);
            GetThreadContext(thread, &context);
            fprintf(stderr, "oracle : boucle sans fin en %08lx\n", context.Eip);
            fflush(stderr);
            ExitProcess(3);
        }
    }
}

/* Relance ce programme suspendu, le temps de lui réserver l'adresse du jeu
 * avant que Windows n'y range autre chose ; il hérite de nos tuyaux. */
static void restart_with_room(const char *path)
{
    char self[MAX_PATH], line[3 * MAX_PATH];
    STARTUPINFOA start = {.cb = sizeof start, .dwFlags = STARTF_USESTDHANDLES};
    PROCESS_INFORMATION process;
    start.hStdInput = GetStdHandle(STD_INPUT_HANDLE);
    start.hStdOutput = GetStdHandle(STD_OUTPUT_HANDLE);
    start.hStdError = GetStdHandle(STD_ERROR_HANDLE);
    for (HANDLE *h = &start.hStdInput; h <= &start.hStdError; h++)
        SetHandleInformation(*h, HANDLE_FLAG_INHERIT, HANDLE_FLAG_INHERIT);
    /* Le programme relancé s'arrête avec nous. */
    HANDLE job = CreateJobObjectA(NULL, NULL);
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION limits = {.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE};
    SetInformationJobObject(job, JobObjectExtendedLimitInformation, &limits, sizeof limits);
    GetModuleFileNameA(NULL, self, sizeof self);
    snprintf(line, sizeof line, "\"%s\" \"%s\" ready", self, path);
    /* La pile du processus neuf tombe parfois à cette adresse, au hasard. */
    for (int attempt = 0; attempt < 200; attempt++) {
        if (!CreateProcessA(self, line, NULL, NULL, TRUE, CREATE_SUSPENDED, NULL, NULL, &start, &process))
            fail("relance impossible");
        AssignProcessToJobObject(job, process.hProcess);
        if (VirtualAllocEx(process.hProcess, (void *)BASE, IMAGE, MEM_RESERVE | MEM_COMMIT, PAGE_EXECUTE_READWRITE)) {
            DWORD code;
            ResumeThread(process.hThread);
            WaitForSingleObject(process.hProcess, INFINITE);
            GetExitCodeProcess(process.hProcess, &code);
            if (code)
                fprintf(stderr, "oracle : fin %08lx\n", code);
            return;
        }
        TerminateProcess(process.hProcess, 2);
        CloseHandle(process.hThread);
        CloseHandle(process.hProcess);
    }
    fail("l'adresse 0x00400000 est prise");
}

static void load(const char *path)
{
    FILE *f = fopen(path, "rb");
    if (!f)
        fail("exe illisible");
    fseek(f, 0, SEEK_END);
    long size = ftell(f);
    rewind(f);
    image_file = malloc(size);
    if (fread(image_file, 1, size, f) != (size_t)size)
        fail("exe tronqué");
    fclose(f);
    headers = (IMAGE_NT_HEADERS32 *)(image_file + ((IMAGE_DOS_HEADER *)image_file)->e_lfanew);
    load_sections(0);
    bind_imports();
    /* operator new, operator delete : les seuls appels au système de la
     * logique de match (la liste des obstacles). */
    replace(0x008ce10b, malloc);
    replace(0x008ceeb8, free);
}

/* Le coprocesseur du jeu : Direct3D 9 le met en simple précision. */
static void game_fpu(void)
{
    unsigned short control = 0x007f;
    __asm__ volatile("fninit; fldcw %0" : : "m"(control));
}

static void read_all(void *to, size_t size)
{
    if (fread(to, 1, size, stdin) != size)
        exit(0);
}

static int32_t word(void)
{
    int32_t v;
    read_all(&v, 4);
    return v;
}

static void answer(void)
{
    /* std::vector : début et fin en +4 et +8. */
    uint8_t *first = *(uint8_t **)(match + 0x2cb4 + 4), *last = *(uint8_t **)(match + 0x2cb4 + 8);
    static uint8_t obstacles[OBSTACLES * 0x34];
    int32_t count = first ? (last - first) / 0x34 : 0;
    if (count > OBSTACLES)
        fail("trop d'obstacles");
    memset(obstacles, 0, sizeof obstacles);
    if (count > 0)
        memcpy(obstacles, first, count * 0x34);
    fwrite(match, 1, MATCH, stdout);
    fwrite((void *)DATA_FROM, 1, DATA_TO - DATA_FROM, stdout);
    uint32_t seed = SEED;
    fwrite(&seed, 4, 1, stdout);
    fwrite(&count, 4, 1, stdout);
    fwrite(obstacles, 1, sizeof obstacles, stdout);
    fflush(stdout);
    /* FUN_00420a90 : les sons de l'image joués, leur place se libère. */
    for (int i = 0; i < 32; i++)
        match[0x5e70 + i * 8] = 0;
}

static void new_match(void)
{
    int32_t kind0 = word(), kind1 = word(), stage = word(), seed = word(), level = word();
    load_sections(1);
    memset(match, 0, MATCH + 0x1000);
    game_fpu();
    ((Method1)0x0040b240)(match, 0);
    *(void **)(match + 4) = input;
    *(int32_t *)(match + 8) = kind0;
    *(int32_t *)(match + 8 + 0x15e8) = kind1;
    *(int32_t *)(match + 0x2bec) = level;
    ((Method)0x004177f0)(match);
    ((Method)0x0040c220)(match);
    SEED = seed;
    *(int32_t *)(match + 0x15f34) = stage;
    ((Method1)0x008696e0)(match, stage);
}

/* Un sprite posé : l'adresse d'où il l'est, et celle d'où sa fonction est
 * appelée ; sa feuille, son mélange, sa teinte, ses quatre sommets. */
typedef struct {
    uint32_t from, caller;
    int32_t slot, source, destination;
    uint32_t color;
    float at[4][4]; /* x, y, u, v */
} Quad;

/* Le sommet du jeu (XYZRHW | DIFFUSE | TEX1). */
typedef struct {
    float x, y, z, rhw;
    uint32_t color;
    float u, v;
} Vertex;

#define QUADS 20000
#define SHEETS 100
static Quad quads[QUADS];
static int32_t quad_count;
static Vertex vertices[4];
static int32_t states[256], texture;
static char sheet_names[SHEETS][32];

/* La fausse carte et son tampon de sommets : des tables de fonctions COM où
 * les seules entrées qu'appelle le jeu sont remplies. */
static void *device_calls[128], *buffer_calls[16];
static void **device = device_calls, **buffer = buffer_calls;
/* L'application (`App`), son objet de dessin et son enrobage de Direct3D. */
static uint8_t app[0x200], drawer[0x1000], d3d[0x100];

static HRESULT __stdcall no_call(void *self)
{
    fail("appel Direct3D imprévu");
    return 0;
}
static HRESULT __stdcall ok(void *self)
{
    return 0;
}
static HRESULT __stdcall present(void *self, void *a, void *b, void *c, void *d)
{
    return 0;
}
static HRESULT __stdcall clear(void *self, DWORD n, void *rects, DWORD flags, DWORD color, float z, DWORD stencil)
{
    return 0;
}
static HRESULT __stdcall create_buffer(void *self, UINT size, DWORD usage, DWORD fvf, DWORD pool, void **out, void *shared)
{
    *out = &buffer;
    return 0;
}
static HRESULT __stdcall set_state(void *self, DWORD state, DWORD value)
{
    states[state & 255] = value;
    return 0;
}
static HRESULT __stdcall set_texture(void *self, DWORD stage, void *sheet)
{
    texture = (int32_t)sheet - 1;
    return 0;
}
static HRESULT __stdcall set_fvf(void *self, DWORD fvf)
{
    return 0;
}
static HRESULT __stdcall set_source(void *self, UINT stream, void *data, UINT offset, UINT stride)
{
    return 0;
}
static HRESULT __stdcall lock(void *self, UINT offset, UINT size, void **data, DWORD flags)
{
    *data = vertices;
    return 0;
}
static HRESULT __stdcall draw_primitive(void *self, DWORD type, UINT start, UINT count)
{
    if (type != 5 || count != 2 || quad_count == QUADS)
        fail("sprite imprévu");
    /* D3DRS_ALPHABLENDENABLE, D3DRS_SRCBLEND, D3DRS_DESTBLEND */
    Quad *q = &quads[quad_count++];
    /* Le jeu garde `ebp` : son cadre, puis l'adresse de retour. */
    uint32_t *frame = *(uint32_t **)__builtin_frame_address(0);
    q->from = (uint32_t)__builtin_return_address(0);
    q->caller = frame[1];
    q->slot = texture;
    q->source = states[0x1b] ? states[0x13] : -1;
    q->destination = states[0x14];
    q->color = vertices[0].color;
    for (int i = 0; i < 4; i++) {
        q->at[i][0] = vertices[i].x;
        q->at[i][1] = vertices[i].y;
        q->at[i][2] = vertices[i].u;
        q->at[i][3] = vertices[i].v;
        if (vertices[i].color != q->color)
            fail("sprite de plusieurs teintes");
    }
    return 0;
}

/* FUN_0040ae80 : charge la feuille `name` à l'emplacement `slot`. */
static void __thiscall load_sheet(void *self, const char *name, int32_t slot)
{
    snprintf(sheet_names[slot], sizeof sheet_names[slot], "%s", name);
    ((int32_t *)drawer)[1 + slot] = slot + 1;
}

static void set_up_drawing(void)
{
    for (int i = 0; i < 128; i++)
        device_calls[i] = no_call;
    for (int i = 0; i < 16; i++)
        buffer_calls[i] = no_call;
    device_calls[0x0c / 4] = ok; /* TestCooperativeLevel */
    device_calls[0x44 / 4] = present;
    device_calls[0x68 / 4] = create_buffer;
    device_calls[0xa4 / 4] = ok; /* BeginScene */
    device_calls[0xa8 / 4] = ok; /* EndScene */
    device_calls[0xac / 4] = clear;
    device_calls[0xe4 / 4] = set_state;
    device_calls[0x104 / 4] = set_texture;
    device_calls[0x144 / 4] = draw_primitive;
    device_calls[0x164 / 4] = set_fvf;
    device_calls[0x190 / 4] = set_source;
    buffer_calls[0x2c / 4] = lock;
    buffer_calls[0x30 / 4] = ok; /* Unlock */
    replace(0x0040ae80, load_sheet);
    *(void **)(d3d + 4) = &device;
    *(void **)drawer = &device;
    *(void **)(app + 0x10) = d3d;
    *(void **)(app + 0x20) = match;
    *(void **)(app + 0x24) = drawer;
    *(int32_t *)(app + 0xcc) = 9;
}

/* Les feuilles communes, puis celles du stage et des deux joueurs. */
static void load_sheets(void)
{
    memset(sheet_names, 0, sizeof sheet_names);
    ((Method)0x004099f0)(drawer);
    ((Method1)0x0040adc0)(drawer, *(int32_t *)(match + 0x15f34));
    ((Method1)0x0040ac60)(drawer, *(int32_t *)(match + 8));
    ((Method1)0x0040ad10)(drawer, *(int32_t *)(match + 8 + 0x15e8));
    int32_t count = 0;
    for (int32_t slot = 0; slot < SHEETS; slot++)
        count += sheet_names[slot][0] != 0;
    fwrite(&count, 4, 1, stdout);
    for (int32_t slot = 0; slot < SHEETS; slot++)
        if (sheet_names[slot][0]) {
            fwrite(&slot, 4, 1, stdout);
            fwrite(sheet_names[slot], 1, sizeof sheet_names[slot], stdout);
        }
    fflush(stdout);
}

static void draw(void)
{
    quad_count = 0;
    game_fpu();
    memcpy(app + 0xd8, shake, sizeof shake);
    running = 1;
    ((Method)0x00419540)(app);
    running = 0;
    images++;
    fwrite(&quad_count, 4, 1, stdout);
    fwrite(quads, sizeof *quads, quad_count, stdout);
    uint32_t seed = SEED;
    fwrite(&seed, 4, 1, stdout);
    fflush(stdout);
}

static void step(void)
{
    int32_t arcade = word();
    for (int j = 0; j < 2; j++)
        read_all(input[j], 8);
    game_fpu();
    running = 1;
    ((MethodPtr)0x00413020)(match, shake);
    ((Method)0x0086a9a0)(match);
    ((Method1)0x0040afb0)(match, arcade);
    ((Method)0x00406b80)(match);
    running = 0;
    images++;
}

int main(int argc, char **argv)
{
    if (argc < 2)
        fail("usage : oracle.exe <CPDP.exe>");
    if (argc == 2) {
        restart_with_room(argv[1]);
        return 0;
    }
    /* Vectorisé : les gardes d'exception du jeu, sans son démarrage, planteraient. */
    AddVectoredExceptionHandler(1, crashed);
    _setmode(_fileno(stdin), _O_BINARY);
    _setmode(_fileno(stdout), _O_BINARY);
    load(argv[1]);
    match = calloc(1, MATCH + 0x1000);
    set_up_drawing();
    HANDLE thread;
    DuplicateHandle(GetCurrentProcess(), GetCurrentThread(), GetCurrentProcess(), &thread, 0, FALSE, DUPLICATE_SAME_ACCESS);
    CreateThread(NULL, 0, watch, thread, 0, NULL);
    for (;;) {
        char command;
        read_all(&command, 1);
        switch (command) {
        case 'N':
            new_match();
            answer();
            break;
        case 'S':
            step();
            answer();
            break;
        case 'P': {
            int32_t offset = word();
            *(int32_t *)(match + offset) = word();
            break;
        }
        case 'G': {
            int32_t address = word();
            *(int32_t *)address = word();
            break;
        }
        case 'L':
            load_sheets();
            break;
        case 'Z': {
            int32_t slot = word();
            read_all(drawer + 0x194 + slot * 0x1c, 8);
            break;
        }
        case 'D':
            draw();
            break;
        default:
            fail("commande inconnue");
        }
    }
}
