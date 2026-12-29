// Liste les fonctions qui RÉFÉRENCENT les adresses données (appels directs ou
// via pointeur stocké). Pour chaque référence, imprime la fonction contenante
// et son adresse → à décompiler avec DecompileAt. Sert à trouver l'appelant
// d'une fonction appelée indirectement (invisible au call-graph classique).
// Usage : -postScript ListCallers.java 524aa0 51f1c0
// Lecture seule. @category CPDP
import ghidra.app.script.GhidraScript;
import ghidra.program.model.address.Address;
import ghidra.program.model.listing.Function;
import ghidra.program.model.symbol.Reference;
import ghidra.program.model.symbol.ReferenceManager;

public class ListCallers extends GhidraScript {
    @Override
    public void run() throws Exception {
        ReferenceManager rm = currentProgram.getReferenceManager();
        for (String arg : getScriptArgs()) {
            Address target = toAddr(Long.parseLong(arg, 16));
            println("== refs vers " + target + " ==");
            for (Reference ref : rm.getReferencesTo(target)) {
                Address from = ref.getFromAddress();
                Function f = getFunctionContaining(from);
                String fn = (f == null) ? "(hors fonction)" : f.getName() + " @ " + f.getEntryPoint();
                println("  " + ref.getReferenceType() + " depuis " + from + "  dans " + fn);
            }
        }
    }
}
