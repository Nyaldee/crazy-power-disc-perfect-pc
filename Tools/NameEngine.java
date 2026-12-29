// Nomme les fonctions-moteur partagées par les 9 combattants, pour que leur
// pseudo-C se lise de lui-même (sound_push(5) au lieu de FUN_00413470(5)).
// Noms établis par lecture (voir docs/moteur.md, « pierre de Rosette ») ;
// seules les fonctions sûres sont nommées. À relancer si on recrée le projet.
// Écriture : sauvegarde dans le projet.
// @category CPDP
import ghidra.app.script.GhidraScript;
import ghidra.program.model.listing.Function;
import ghidra.program.model.symbol.SourceType;

public class NameEngine extends GhidraScript {
    // adresse (hex), nom, raison
    private static final String[][] NAMES = {
        {"00420ff0", "input_for",    "joueur*0x98 + base : bloc d'entrees du joueur (7 octets)"},
        {"00548ee0", "resolve_move", "entrees -> etat+vitesse ; anneau d'historique + tables de coups"},
        {"00413470", "sound_push",   "pousse un id de son dans la file (31 slots, +0x5e70)"},
        {"0046b080", "fx_emit",      "emetteur d'effets : switch sur le type d'effet"},
        {"00413360", "fx_emit_a",    "emetteur de particules (variante)"},
        {"00413250", "fx_emit_b",    "emetteur de particules (variante)"},
        {"0044d240", "cosf_deg",     "cos (vx = cosf * vitesse ; arg deja visible)"},
        {"0044d280", "sinf_deg",     "sin (vy = sinf * vitesse ; arg deja visible)"},
        {"00401b20", "collide_box",  "collision AABB au sol + proximite z (porte : collision.rs)"},
        {"00495a80", "disc_shadow",  "predicteur du point de chute du disque (ombre au sol -> +0x2bdc/+0x2be0)"},
        {"0040afb0", "match_update", "boucle de match : particules, joueurs, disque, rendu ; gele si +0x21a58>0"},
        {"004170f0", "players_update", "dispatcher des 2 joueurs : switch(sorte) -> controle + physique, hitstop +0x21a5c/60"},
        {"00417a50", "players_trail", "enregistre la trainee (etat,x,y,z) des 2 joueurs sur 0x33 frames"},
        {"005457d0", "jet_physics",  "jet : integrateur de position + clamp au court (passe physique)"},
        {"00544ed0", "jet_get_hit",  "jet : touche par le disque -> etat 0x3c, rebond, puissance"},
        {"00767370", "round_flow",   "machine a etats de la manche/score (phase +0x2d90) : service, cote du disque, point (poses 0xc8/0xc9), reset"},
        {"007677a0", "round_serve",  "service : relance le disque principal apres un point (phases 3/4, image 0x1c)"},
        {"0044db90", "discs_physics","physique des 4 disques volants +0x2ccc[i] : x+=vx/y+=vy/z-=vz, clamp court, gravite 0.28, rebond"},
        {"0044d2c0", "discs_timers", "durees des disques volants : 0x208 vol, 0x20a impact 0x22f, 0x20b retombee 0x13f -> disparition"},
    };

    @Override
    public void run() throws Exception {
        for (String[] n : NAMES) {
            Function f = getFunctionAt(toAddr(Long.parseLong(n[0], 16)));
            if (f == null) {
                println("// pas de fonction a " + n[0]);
                continue;
            }
            f.setName(n[1], SourceType.USER_DEFINED);
            println("// " + n[0] + " -> " + n[1] + "  (" + n[2] + ")");
        }
    }
}
