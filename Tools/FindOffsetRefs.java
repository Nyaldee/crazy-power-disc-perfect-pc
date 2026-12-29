// Balaye tout le binaire et liste les fonctions dont une instruction a un
// opérande mémoire avec l'un des déplacements donnés en argument (hex). Sert à
// retrouver qui lit/écrit un champ de l'objet de jeu (ex. drapeaux de but,
// phase de manche) quand on n'a pas encore décompilé la fonction concernée.
// Usage : -postScript FindOffsetRefs.java 15f7c 15f84 2d90
// Lecture seule.
// @category CPDP
import ghidra.app.script.GhidraScript;
import ghidra.program.model.listing.Function;
import ghidra.program.model.listing.Instruction;
import ghidra.program.model.listing.InstructionIterator;
import ghidra.program.model.scalar.Scalar;

import java.util.HashMap;
import java.util.HashSet;
import java.util.Map;
import java.util.Set;
import java.util.TreeSet;

public class FindOffsetRefs extends GhidraScript {
    @Override
    public void run() throws Exception {
        Set<Long> targets = new HashSet<>();
        for (String a : getScriptArgs()) {
            targets.add(Long.parseLong(a, 16));
        }
        Map<Function, Set<Long>> hits = new HashMap<>();
        InstructionIterator it = currentProgram.getListing().getInstructions(true);
        while (it.hasNext()) {
            Instruction ins = it.next();
            for (int op = 0; op < ins.getNumOperands(); op++) {
                for (Object o : ins.getOpObjects(op)) {
                    if (o instanceof Scalar) {
                        long v = ((Scalar) o).getUnsignedValue();
                        if (targets.contains(v)) {
                            Function f = getFunctionContaining(ins.getAddress());
                            if (f != null) {
                                hits.computeIfAbsent(f, k -> new HashSet<>()).add(v);
                            }
                        }
                    }
                }
            }
        }
        for (Map.Entry<Function, Set<Long>> e : hits.entrySet()) {
            TreeSet<Long> sorted = new TreeSet<>(e.getValue());
            StringBuilder sb = new StringBuilder();
            for (Long v : sorted) {
                sb.append(String.format("0x%x ", v));
            }
            println(e.getKey().getName() + " @ " + e.getKey().getEntryPoint() + " : " + sb);
        }
    }
}
