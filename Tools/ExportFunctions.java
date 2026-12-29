// Exporte la liste de toutes les fonctions de l'exécutable, une par ligne
// (séparées par des tabulations) : adresse, nom, taille en octets, adresses
// des fonctions qu'elle appelle, et 1 si une donnée pointe dessus (une table
// de fonctions, un gestionnaire). Sert à situer une
// fonction et ses appels. Argument : fichier de sortie. Lecture seule.
// @category CPDP
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.listing.Function;
import ghidra.program.model.symbol.Reference;

import java.io.File;
import java.io.PrintWriter;
import java.util.Set;
import java.util.StringJoiner;
import java.util.TreeSet;

public class ExportFunctions extends GhidraScript {
    @Override
    protected void run() throws Exception {
        String out = getScriptArgs()[0];
        try (PrintWriter w = new PrintWriter(new File(out), "UTF-8")) {
            for (Function f : currentProgram.getFunctionManager().getFunctions(true)) {
                // Triées par adresse : Ghidra les rend dans un ordre qui change
                // d'un passage à l'autre.
                Set<Address> called = new TreeSet<>();
                for (Function c : f.getCalledFunctions(monitor)) {
                    called.add(c.getEntryPoint());
                }
                StringJoiner callees = new StringJoiner(",");
                for (Address a : called) {
                    callees.add(a.toString());
                }
                boolean data = false;
                for (Reference r : getReferencesTo(f.getEntryPoint())) {
                    if (!r.getReferenceType().isCall() && !r.getReferenceType().isJump()) {
                        data = true;
                        break;
                    }
                }
                w.println(f.getEntryPoint() + "\t" + f.getName() + "\t" + f.getBody().getNumAddresses() + "\t" + callees + "\t" + (data ? 1 : 0));
            }
        }
    }
}
