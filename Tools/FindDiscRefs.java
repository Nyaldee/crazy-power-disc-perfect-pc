// Trouve l'intégrateur du disque principal. Scanne toutes les instructions et
// liste les fonctions dont un opérande mémoire a un déplacement parmi les
// champs du disque (+0x2c10 x, +0x2c14 y, +0x2c18 z, +0x2c28 vx, +0x2c2c vy,
// +0x2c30 vz). Affiche celles qui touchent à la fois la position (+0x2c10) et
// la vitesse (+0x2c28) : l'intégrateur « x += vx » en fait partie. Lecture seule.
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

public class FindDiscRefs extends GhidraScript {
    @Override
    public void run() throws Exception {
        Set<Long> targets = new HashSet<>();
        for (long t : new long[] { 0x2c10, 0x2c14, 0x2c18, 0x2c28, 0x2c2c, 0x2c30 }) {
            targets.add(t);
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
            Set<Long> s = e.getValue();
            if (s.contains(0x2c10L) && s.contains(0x2c28L)) {
                TreeSet<Long> sorted = new TreeSet<>(s);
                StringBuilder sb = new StringBuilder();
                for (Long v : sorted) {
                    sb.append(String.format("0x%x ", v));
                }
                println(e.getKey().getName() + " @ " + e.getKey().getEntryPoint() + " : " + sb);
            }
        }
    }
}
