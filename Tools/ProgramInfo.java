// Affiche ce que le projet Ghidra a importé : le chemin et l'empreinte MD5 de
// l'exe d'origine, la base d'image et les blocs de mémoire. Sert à vérifier
// que le projet analyse bien l'exe du jeu (et pas une autre version).
// Lecture seule ; rien n'est exécuté.
// @category CPDP

import ghidra.app.script.GhidraScript;
import ghidra.program.model.mem.MemoryBlock;

public class ProgramInfo extends GhidraScript {
    @Override
    protected void run() throws Exception {
        println("exe : " + currentProgram.getExecutablePath());
        println("md5 : " + currentProgram.getExecutableMD5());
        println("base : " + currentProgram.getImageBase());
        for (MemoryBlock b : currentProgram.getMemory().getBlocks()) {
            println("bloc " + b.getName() + " " + b.getStart() + ".." + b.getEnd());
        }
    }
}
