// Décompile en C, dans un fichier, les fonctions aux adresses données
// (hexadécimal, adresses Ghidra), chacune avec la valeur des données qu'elle
// lit. C'est l'outil principal pour un binaire sans symboles : on part des
// adresses repérées autrement (chaînes de chemins d'assets, point d'entrée,
// références croisées) et on remonte. À défaut d'adresse, un nom de fonction
// (si on en a déjà renommé).
// Arguments : fichier de sortie ; une ou plusieurs adresses ou noms.
// Lecture seule ; rien n'est exécuté.
// @category CPDP

import ghidra.app.decompiler.DecompInterface;
import ghidra.app.decompiler.DecompileResults;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.listing.Function;
import ghidra.program.model.listing.Instruction;
import ghidra.program.model.mem.Memory;
import ghidra.program.model.symbol.RefType;
import ghidra.program.model.symbol.Reference;

import java.io.File;
import java.io.PrintWriter;
import java.util.Arrays;
import java.util.Set;
import java.util.TreeSet;

public class DecompileAt extends GhidraScript {
    @Override
    public void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length < 2) {
            printerr("Arguments : fichier de sortie, puis une ou plusieurs adresses ou noms.");
            return;
        }
        File out = new File(args[0]);
        DecompInterface decomp = new DecompInterface();
        decomp.openProgram(currentProgram);
        Memory memory = currentProgram.getMemory();
        File parent = out.getAbsoluteFile().getParentFile();
        if (parent != null) {
            parent.mkdirs();
        }
        int count = 0;
        try (PrintWriter w = new PrintWriter(out, "UTF-8")) {
            w.println("// Pseudo-C décompilé par Ghidra (Crazy Power Disc Perfect, PC),");
            w.println("// fonctions : " + String.join(" ", Arrays.copyOfRange(args, 1, args.length)));
            for (int i = 1; i < args.length; i++) {
                String arg = args[i];
                // Adresse hexadécimale, ou à défaut nom de fonction.
                Function f = arg.matches("[0-9a-fA-F]+")
                    ? getFunctionContaining(toAddr(Long.parseLong(arg, 16)))
                    : findByName(arg);
                w.println();
                if (f == null) {
                    w.println("// rien à " + arg);
                    println("rien à " + arg);
                    continue;
                }
                w.println("// " + f.getName(true) + " @ " + f.getEntryPoint());
                DecompileResults r = decomp.decompileFunction(f, 120, monitor);
                w.println(r.decompileCompleted() ? r.getDecompiledFunction().getC() : "// échec : " + r.getErrorMessage());
                for (Address a : dataReadBy(f)) {
                    try {
                        int bits = memory.getInt(a);
                        w.printf("//   donnée %s : %d (0x%08x), flottant %s%n", a, bits, bits, Float.intBitsToFloat(bits));
                    } catch (Exception e) {
                        w.printf("//   donnée %s : illisible%n", a);
                    }
                }
                count++;
            }
        }
        decomp.dispose();
        println("exporté : " + count + " fonctions dans " + out);
    }

    /** Les adresses de données que la fonction référence, dans l'ordre. */
    private Set<Address> dataReadBy(Function f) {
        Memory memory = currentProgram.getMemory();
        Set<Address> data = new TreeSet<>();
        for (Instruction ins : currentProgram.getListing().getInstructions(f.getBody(), true)) {
            for (Reference ref : ins.getReferencesFrom()) {
                RefType t = ref.getReferenceType();
                if (t.isData() && memory.contains(ref.getToAddress())) {
                    data.add(ref.getToAddress());
                }
            }
        }
        return data;
    }

    private Function findByName(String name) {
        for (Function f : currentProgram.getFunctionManager().getFunctions(true)) {
            if (f.getName(true).endsWith(name)) {
                return f;
            }
        }
        return null;
    }
}
