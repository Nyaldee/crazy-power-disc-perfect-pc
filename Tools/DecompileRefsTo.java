// Décompile en C les fonctions qui RÉFÉRENCENT une ou plusieurs adresses de
// données (une chaîne, une table...). C'est l'entrée naturelle dans un binaire
// sans symboles : on part de l'adresse d'une chaîne connue (ex. le chemin
// « cpdp_data/key.bin », donné par pe_strings.py) et on obtient la ou les
// fonctions qui l'ouvrent, avec les constantes qu'elles lisent.
// Arguments : fichier de sortie ; une ou plusieurs adresses hexadécimales.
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
import java.util.LinkedHashSet;
import java.util.Set;
import java.util.TreeSet;

public class DecompileRefsTo extends GhidraScript {
    @Override
    protected void run() throws Exception {
        String[] args = getScriptArgs();
        File out = new File(args[0]);

        Set<Function> funcs = new LinkedHashSet<>();
        for (int i = 1; i < args.length; i++) {
            Address target = toAddr(Long.parseLong(args[i], 16));
            for (Reference r : getReferencesTo(target)) {
                Function f = getFunctionContaining(r.getFromAddress());
                if (f != null) {
                    funcs.add(f);
                }
            }
            println("réf. vers " + target + " : " + funcs.size() + " fonction(s) cumulée(s)");
        }

        DecompInterface decompiler = new DecompInterface();
        decompiler.openProgram(currentProgram);
        Memory memory = currentProgram.getMemory();
        out.getParentFile().mkdirs();
        try (PrintWriter w = new PrintWriter(out, "UTF-8")) {
            w.println("// Pseudo-C décompilé par Ghidra (Crazy Power Disc Perfect, PC),");
            w.println("// fonctions référençant : " + String.join(" ", java.util.Arrays.copyOfRange(args, 1, args.length)));
            for (Function f : funcs) {
                w.println();
                w.println("// " + f.getName() + " @ " + f.getEntryPoint());
                DecompileResults r = decompiler.decompileFunction(f, 120, monitor);
                w.println(r.decompileCompleted() ? r.getDecompiledFunction().getC() : "// échec : " + r.getErrorMessage());
                Set<Address> data = new TreeSet<>();
                for (Instruction ins : currentProgram.getListing().getInstructions(f.getBody(), true)) {
                    for (Reference ref : ins.getReferencesFrom()) {
                        RefType t = ref.getReferenceType();
                        if (t.isData() && memory.contains(ref.getToAddress())) {
                            data.add(ref.getToAddress());
                        }
                    }
                }
                for (Address a : data) {
                    try {
                        int bits = memory.getInt(a);
                        w.printf("//   donnée %s : %d (0x%08x), flottant %s%n", a, bits, bits, Float.intBitsToFloat(bits));
                    } catch (Exception e) {
                        w.printf("//   donnée %s : illisible%n", a);
                    }
                }
            }
        }
        println("exporté : " + funcs.size() + " fonctions dans " + out);
    }
}
