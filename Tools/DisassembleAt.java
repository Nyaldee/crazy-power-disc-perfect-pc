// Écrit dans un fichier le code machine des fonctions aux adresses données
// (hexadécimal, adresses Ghidra) : une instruction par ligne, avec son
// adresse. Pour trancher là où le pseudo-C perd des arguments (appels dont
// Ghidra ne voit pas la pile, helpers du coprocesseur).
// Arguments : fichier de sortie ; une ou plusieurs adresses.
// Lecture seule ; rien n'est exécuté.
// @category CPDP

import ghidra.app.script.GhidraScript;
import ghidra.program.model.listing.Function;
import ghidra.program.model.listing.Instruction;

import java.io.File;
import java.io.PrintWriter;

public class DisassembleAt extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length < 2) {
            printerr("Arguments : fichier de sortie, puis une ou plusieurs adresses.");
            return;
        }
        File out = new File(args[0]);
        try (PrintWriter w = new PrintWriter(out, "UTF-8")) {
            for (int i = 1; i < args.length; i++) {
                Function f = getFunctionContaining(toAddr(Long.parseLong(args[i], 16)));
                w.println();
                if (f == null) {
                    w.println("// rien à " + args[i]);
                    continue;
                }
                w.println("// " + f.getName(true) + " @ " + f.getEntryPoint());
                for (Instruction ins : currentProgram.getListing().getInstructions(f.getBody(), true)) {
                    w.println(ins.getAddress() + "  " + ins);
                }
            }
        }
        println("désassemblé : " + (args.length - 1) + " fonctions dans " + out);
    }
}
