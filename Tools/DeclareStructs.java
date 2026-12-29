// Déclare dans le projet les structures établies dans docs/moteur.md et les
// applique aux fonctions qui les reçoivent, pour que le pseudo-C lise
// « this->disc.x » au lieu de « *(float *)((int)this + 0x2c10) ».
//
// - App (0x158 octets) : l'objet application, créé par WinMain. Son « this »
//   est posé sur la liste fermée des fonctions établies dans le doc
//   (machine à états, dessin, menus...).
// - Match : l'objet du match, que l'application tient en App.match (les deux
//   joueurs, à partir de +8, l'état de l'ordinateur juste après, le disque
//   principal, les disques volants, les pools d'objets et de particules, le
//   court...). Une fonction __thiscall reçoit un Match
//   quand son pseudo-C lit au moins deux champs propres au match sur son
//   « this » : preuve par l'usage, pas par supposition.
//
// Seuls les champs établis sont nommés ; le reste est laissé vide, et un
// champ dont le doc donne deux rôles contradictoires n'est pas posé.
// Une fonction est rangée dans la classe App ou Match : Ghidra type alors
// son « this » en App * ou Match *. Celles dont le pseudo-C ne se calcule
// plus alors dans le délai des exports sont ressorties de la classe.
//
// Écriture : sauvegarde dans le projet. À lancer après CommitParams.
// @category CPDP
import ghidra.app.decompiler.DecompInterface;
import ghidra.app.decompiler.DecompileResults;
import ghidra.app.script.GhidraScript;
import ghidra.app.util.NamespaceUtils;
import ghidra.program.model.data.*;
import ghidra.program.model.listing.Function;
import ghidra.program.model.listing.GhidraClass;
import ghidra.program.model.listing.VariableUtilities;
import ghidra.program.model.symbol.Namespace;
import ghidra.program.model.symbol.SourceType;

import java.util.ArrayList;
import java.util.List;
import java.util.Set;
import java.util.TreeSet;
import java.util.regex.Matcher;
import java.util.regex.Pattern;

public class DeclareStructs extends GhidraScript {
    private static final int APP_SIZE = 0x158;
    private static final int PLAYER_SIZE = 0x15e8;
    /** Fin du dernier champ établi de Match. */
    private static final int MATCH_SIZE = 0x21a88;
    /** Le délai de décompilation des exports (DecompileAt.java), en secondes. */
    private static final int DECOMPILE_LIMIT = 120;

    /** Les fonctions dont le « this » est l'application (docs/moteur.md). */
    private static final long[] APP_FUNCTIONS = {
        0x00404c30L, // boucle principale
        0x00417f00L, // machine à états (vtable[0])
        0x00419540L, // dessin de chaque écran (vtable[1])
        0x00420920L, // écran VS
        0x0041e310L, // menu-titre
        0x0041e710L, // sélection ARCADE
        0x0041f960L, // sélection VERSUS
        0x0041f670L, // menu de pause
        0x0041f3b0L, // continue
        0x0041f580L, // la fin
    };

    // Champs propres au match (au-delà des deux joueurs), qui servent de
    // preuve qu'un « this » est bien un Match.
    private static final int[] MATCH_MARKERS = {
        0x2bfc, 0x2c10, 0x2c14, 0x2c18, 0x2c28, 0x2c2c, 0x2c30, 0x2c44, 0x2c48,
        0x2ccc, 0x2cec, 0x15f34, 0x15f38, 0x15f3c, 0x15f40, 0x15f44, 0x15f9c,
        0x1adbc, 0x21a54, 0x21a58, 0x21a64, 0x21a80, 0x21a84, 0x5e70, 0x5f68,
    };

    private final DataType i32 = IntegerDataType.dataType;
    private final DataType f32 = FloatDataType.dataType;
    private final DataType u8 = ByteDataType.dataType;
    private final DataType ptr = PointerDataType.dataType;

    @Override
    public void run() throws Exception {
        DataTypeManager dtm = currentProgram.getDataTypeManager();
        CategoryPath cat = new CategoryPath("/CPDP");

        Structure player = add(dtm, player(cat, dtm));
        Structure disc = add(dtm, mainDisc(cat, dtm));
        Structure flying = add(dtm, flyingDisc(cat, dtm));
        Structure sound = new StructureDataType(cat, "SoundSlot", 8, dtm);
        field(sound, 0x00, u8, "used", null);
        field(sound, 0x04, i32, "id", "id de son, voir FUN_00830960");
        sound = add(dtm, sound);

        GhidraClass matchClass = classNamed("Match");
        Structure match = classStruct(matchClass, dtm, MATCH_SIZE);
        field(match, 0x0004, ptr, "input", "l'objet des entrées, passé à input_for");
        field(match, 0x0008, new ArrayDataType(player, 2, PLAYER_SIZE), "players", null);
        field(match, 0x2bd8, i32, "ai_move", "coup choisi par l'ordinateur (variante de lancer, 100, 0x6e...)");
        field(match, 0x2bdc, new ArrayDataType(f32, 3, 4), "ai_target", "position prévue du disque (x, y, z), FUN_00495bc0");
        field(match, 0x2bec, i32, "cpu_level", "niveau de l'ordinateur, FUN_00421920 ; petit = fort");
        field(match, 0x2bf0, f32, "ai_angle", "angle de marche de l'ordinateur, en degrés");
        field(match, 0x2bf8, u8, "ai_mode", "rebattu toutes les 240 images, rôle non établi");
        field(match, 0x2bfc, i32, "end_flag", "100 : match fini");
        field(match, 0x2c10, disc, "disc", "le disque principal");
        field(match, 0x2cc8, new ArrayDataType(flying, 4, 0x30), "flying", "les disques jouables en vol");
        field(match, 0x2d88, f32, "center_line", "ligne centrale, lue par round_flow (FUN_00767370)");
        field(match, 0x2d98, bytes(100, 0x34), "items100", "pool d'objets, FUN_00466b70 / FUN_00466fb0");
        field(match, 0x41e8, bytes(50, 0x34), "items50", null);
        field(match, 0x5e70, new ArrayDataType(sound, 32, 8), "sounds",
            "file des sons, vidée par FUN_00420a90 : sound_push prend les places 0..30, la musique (FUN_004134d0) la 31");
        field(match, 0x15634, bytes(64, 0x24), "fx_queue", "file de FUN_00892c00");
        field(match, 0x15f34, i32, "stage", null);
        field(match, 0x15f38, f32, "court_top", null);
        field(match, 0x15f3c, f32, "court_left", "ligne de but gauche");
        field(match, 0x15f40, f32, "court_right", "ligne de but droite");
        field(match, 0x15f44, f32, "court_bottom", null);
        field(match, 0x15f9c, bytes(500, 0x28), "particles_a", "fx_emit_a");
        field(match, 0x1adbc, bytes(500, 0x28), "particles_b", "fx_emit_b");
        field(match, 0x21a54, f32, "deg2rad", "π/180");
        field(match, 0x21a58, i32, "freeze", "arrêt sur image global");
        field(match, 0x21a64, i32, "timer", null);
        field(match, 0x21a80, i32, "score_p0", null);
        field(match, 0x21a84, i32, "score_p1", null);

        GhidraClass appClass = classNamed("App");
        Structure app = classStruct(appClass, dtm, APP_SIZE);
        field(app, 0x08, ptr, "hwnd", "la fenêtre");
        field(app, 0x0c, ptr, "accelerators", null);
        field(app, 0x20, new PointerDataType(match), "match", null);
        field(app, 0x24, ptr, "drawer", "l'objet des fonctions de dessin (FUN_0087xxxx)");
        field(app, 0xa8, i32, "fps_time", "horodatage du compteur d'images");
        field(app, 0xac, i32, "fps_frames", "images de la seconde en cours");
        field(app, 0xb0, i32, "fps", "images de la seconde passée");
        field(app, 0xcc, i32, "state", "machine à états de FUN_00417f00");
        field(app, 0xd0, i32, "menu", "option du menu-titre");
        field(app, 0xd4, u8, "menu_validated", null);
        field(app, 0xd5, u8, "arcade", "1 en ARCADE, 0 en VERSUS ; passé à match_update");
        field(app, 0xd8, new ArrayDataType(f32, 3, 4), "shake", "secousse d'écran (x, ?, y)");
        field(app, 0xe4, u8, "toggle", "basculé par l'octet [0xc] des entrées de J1, rôle non établi");
        field(app, 0xe8, i32, "arcade_option", "choix du sous-menu ARCADE");
        field(app, 0xf0, i32, "beaten", "adversaires battus en ARCADE");
        field(app, 0xfe, u8, "submenu_open", null);
        field(app, 0xff, u8, "submenu_validated", null);
        field(app, 0x100, i32, "timer", "images depuis l'entrée dans l'état");
        field(app, 0x104, i32, "counter_a", "compteur, et choix des menus de pause / continue");
        field(app, 0x108, i32, "counter_b", null);
        field(app, 0x10c, u8, "validated_p1", null);
        field(app, 0x10d, u8, "validated_p2", null);
        field(app, 0x10e, u8, "skip", null);
        field(app, 0x117, u8, "both_ready", null);
        field(app, 0x118, i32, "ready_timer", "40 images avant de quitter la sélection");
        field(app, 0x11c, u8, "paused", null);
        field(app, 0x120, i32, "stage_index", "VERSUS");
        field(app, 0x124, u8, "char9_unlocked", "meilleur score > 999999");
        field(app, 0x128, ptr, "ranking", "data/ranking.bin, le temps de la lecture");
        field(app, 0x12c, new ArrayDataType(i32, 11, 4), "key", "les 11 entiers de key.bin");

        int apps = 0;
        for (long a : APP_FUNCTIONS) {
            Function f = getFunctionAt(toAddr(a));
            if (f != null) {
                moveToClass(f, appClass);
                apps++;
            }
        }
        int matches = moveMatchFunctions(matchClass);
        println("structures déclarées ; " + apps + " fonctions dans App, " + matches + " dans Match");
        keepDecompilable(appClass);
        keepDecompilable(matchClass);
    }

    /**
     * Ressort de la classe les fonctions que le décompilateur ne finit plus
     * une fois leur « this » typé, dans le délai des exports (DecompileAt).
     * Sur certaines (la réponse de l'ordinateur au super adverse, quelques
     * cerveaux ordinateur), le tableau des deux joueurs le fait tourner sans
     * fin, alors qu'elles se décompilent en quelques secondes sans structure :
     * mieux vaut leurs offsets bruts qu'un export vide.
     */
    private void keepDecompilable(GhidraClass cls) throws Exception {
        List<Function> members = new ArrayList<>();
        for (Function f : currentProgram.getFunctionManager().getFunctions(true)) {
            if (f.getParentNamespace().equals(cls)) {
                members.add(f);
            }
        }
        DecompInterface decomp = new DecompInterface();
        decomp.openProgram(currentProgram);
        int out = 0;
        for (Function f : members) {
            monitor.checkCancelled();
            if (decomp.decompileFunction(f, DECOMPILE_LIMIT, monitor).decompileCompleted()) {
                continue;
            }
            f.setParentNamespace(currentProgram.getGlobalNamespace());
            println("hors de " + cls.getName() + " (pseudo-C non calculable) : " + f.getEntryPoint());
            out++;
            // Le décompilateur arrêté sur délai est à relancer.
            decomp.dispose();
            decomp = new DecompInterface();
            decomp.openProgram(currentProgram);
        }
        decomp.dispose();
        println(cls.getName() + " : " + (members.size() - out) + " fonctions gardées, " + out + " ressorties");
    }

    /**
     * Un bloc joueur, à match + 8 + j·0x15e8. Les offsets du doc sont comptés
     * depuis match + j·0x15e8 : ils valent ceux-ci + 8 (l'état « +0x5c » est
     * ici en 0x54).
     */
    private Structure player(CategoryPath cat, DataTypeManager dtm) {
        Structure s = new StructureDataType(cat, "Player", PLAYER_SIZE, dtm);
        field(s, 0x00, i32, "kind", "sorte du perso, 1..9");
        field(s, 0x04, f32, "x", null);
        field(s, 0x08, f32, "y", null);
        field(s, 0x0c, f32, "z", "hauteur");
        field(s, 0x10, f32, "vx", "vitesse de commande");
        field(s, 0x14, f32, "vy", null);
        field(s, 0x18, f32, "speed", "vitesse de base (12 repos, 11,5 marche) ; accumulateur vertical en 0x34");
        field(s, 0x1c, new ArrayDataType(i32, 4, 4), "body_box", "hurt-box, recalculée chaque image depuis x/y");
        field(s, 0x4c, f32, "anim_phase", "+= 0,01 par image");
        field(s, 0x54, i32, "state", "machine à états du perso");
        field(s, 0x58, f32, "knock_x", "quantité de mouvement reçue");
        field(s, 0x5c, f32, "knock_y", null);
        field(s, 0x60, f32, "knock_z", null);
        field(s, 0x98, i32, "substate", "sous-compteur de l'état");
        field(s, 0x9c, f32, "facing_scale", "sens (±1) ; échelle de tenue 1,0 → 2,2 = la charge");
        field(s, 0x15e4, i32, "super_code", "switch de FUN_0049c690 / FUN_004a0360 ; l'ordinateur lance le super au-delà de 99");
        return s;
    }

    private Structure mainDisc(CategoryPath cat, DataTypeManager dtm) {
        Structure s = new StructureDataType(cat, "MainDisc", 0x60, dtm);
        field(s, 0x00, f32, "x", null);
        field(s, 0x04, f32, "y", null);
        field(s, 0x08, f32, "z", null);
        field(s, 0x14, f32, "gravity", null);
        field(s, 0x18, f32, "vx", null);
        field(s, 0x1c, f32, "vy", null);
        field(s, 0x20, f32, "vz", null);
        field(s, 0x24, new ArrayDataType(i32, 4, 4), "hitbox", "±18 autour de x/y");
        field(s, 0x34, i32, "state", "switch de FUN_0042b8c0 / FUN_0043ad80 (0 repos, 6 tenu...)");
        field(s, 0x38, new ArrayDataType(f32, 3, 4), "momentum", "transmis au joueur touché");
        field(s, 0x44, i32, "settle_timer", "compteur de l'état posé 0x16");
        field(s, 0x4c, f32, "spin_angle", "vol courbe");
        field(s, 0x50, f32, "spin_rate", null);
        field(s, 0x54, f32, "spin_speed", null);
        field(s, 0x5e, u8, "uncatchable", "1 dans les états spéciaux");
        return s;
    }

    /**
     * Une entrée du tableau des disques volants, à match + 0x2cc8 + i·0x30 : le
     * doc compte depuis x (match + 0x2ccc + i·0x30), soit ces offsets − 4.
     */
    private Structure flyingDisc(CategoryPath cat, DataTypeManager dtm) {
        Structure s = new StructureDataType(cat, "FlyingDisc", 0x30, dtm);
        field(s, 0x00, u8, "active", "1 tant que l'entrée sert, remis à 0 quand le disque disparaît");
        field(s, 0x04, f32, "x", null);
        field(s, 0x08, f32, "y", null);
        field(s, 0x0c, f32, "z", null);
        field(s, 0x10, f32, "vx", null);
        field(s, 0x14, f32, "vy", null);
        field(s, 0x18, f32, "vz", null);
        field(s, 0x1c, f32, "gravity", "retirée de vz chaque image");
        field(s, 0x20, f32, "scale", null);
        field(s, 0x24, i32, "state", "0x1fe/0x208 en vol, 0x1ff rebond, 0x20a/0x20b impact");
        field(s, 0x28, i32, "timer", null);
        return s;
    }

    private static Structure add(DataTypeManager dtm, Structure s) {
        return (Structure) dtm.addDataType(s, DataTypeConflictHandler.REPLACE_HANDLER);
    }

    private DataType bytes(int count, int stride) {
        return new ArrayDataType(new ArrayDataType(u8, stride, 1), count, stride);
    }

    private void field(Structure s, int offset, DataType dt, String name, String comment) {
        s.replaceAtOffset(offset, dt, dt.getLength(), name, comment);
    }

    private GhidraClass classNamed(String name) throws Exception {
        Namespace ns = NamespaceUtils.createNamespaceHierarchy(name, null, currentProgram, SourceType.USER_DEFINED);
        return ns instanceof GhidraClass c ? c : NamespaceUtils.convertNamespaceToClass(ns);
    }

    /**
     * La structure liée à la classe, enregistrée dans le projet, vidée et
     * remise à sa taille connue : chaque passage la reconstruit entièrement
     * d'après ce script.
     */
    private static Structure classStruct(GhidraClass cls, DataTypeManager dtm, int size) {
        // findOrCreateClassStruct rend une structure neuve hors du projet si
        // elle n'existe pas encore : on la fait enregistrer avant de la remplir.
        Structure s = (Structure) dtm.resolve(VariableUtilities.findOrCreateClassStruct(cls, dtm), DataTypeConflictHandler.DEFAULT_HANDLER);
        s.deleteAll();
        s.growStructure(size);
        return s;
    }

    private static void moveToClass(Function f, GhidraClass cls) throws Exception {
        f.setParentNamespace(cls);
        f.setCallingConvention("__thiscall");
    }

    /** Range dans Match les fonctions __thiscall qui lisent au moins deux champs du match sur « this ». */
    private int moveMatchFunctions(GhidraClass cls) throws Exception {
        Pattern access = Pattern.compile("\\(int\\)this \\+ (0x[0-9a-f]+)\\)");
        DecompInterface decomp = new DecompInterface();
        decomp.openProgram(currentProgram);
        List<Function> chosen = new ArrayList<>();
        for (Function f : currentProgram.getFunctionManager().getFunctions(true)) {
            monitor.checkCancelled();
            if (f.isThunk() || f.isExternal() || !"__thiscall".equals(f.getCallingConventionName())
                    || !f.getParentNamespace().isGlobal()) {
                continue;
            }
            DecompileResults r = decomp.decompileFunction(f, 60, monitor);
            if (!r.decompileCompleted()) {
                continue;
            }
            Matcher m = access.matcher(r.getDecompiledFunction().getC());
            Set<Integer> seen = new TreeSet<>();
            while (m.find()) {
                int off = Integer.parseInt(m.group(1).substring(2), 16);
                for (int marker : MATCH_MARKERS) {
                    if (off == marker) {
                        seen.add(off);
                    }
                }
            }
            if (seen.size() >= 2) {
                chosen.add(f);
            }
        }
        decomp.dispose();
        for (Function f : chosen) {
            moveToClass(f, cls);
        }
        return chosen.size();
    }
}
