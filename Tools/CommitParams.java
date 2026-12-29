// Enregistre dans le projet les paramètres et le retour que le décompilateur
// trouve à chaque fonction (l'équivalent de « Commit Params/Return » de
// Ghidra, pour tout le programme). Sans ça, une fonction garde une signature
// vide : ses appelants ne montrent pas les arguments qu'ils lui passent
// (« sound_push() » au lieu de « sound_push(10) »).
//
// Seules les fonctions dont la signature n'a jamais été fixée sont touchées :
// celles posées par SetHelpers (ftol, game_rand) ou reconnues par Ghidra
// (bibliothèques) restent telles quelles. Les types enregistrés sont ceux que
// le décompilateur déduit, comme le fait l'analyseur « Decompiler Parameter
// ID » de Ghidra : sans eux, un paramètre plus petit que sa place (un octet
// dans un registre de 4) est refusé.
//
// Une signature enregistrée est verrouillée : le décompilateur ne la revoit
// plus. Les fonctions sont donc traitées de bas en haut du graphe d'appels,
// chacune après celles qu'elle appelle, pour que chaque signature soit lue
// avec celles de ses appelées déjà connues (un « this » simplement transmis,
// une valeur de retour utilisée).
//
// Trois erreurs du décompilateur sur ce binaire MSVC sont évitées :
// - un « PUSH ECX » en tête de fonction ne fait que réserver 4 octets de
//   pile, mais le décompilateur y voit une lecture de ECX, choisit
//   __fastcall et perd le vrai paramètre passé sur la pile. La convention
//   est donc décidée d'après le code machine avant de décompiler : __thiscall
//   si ECX (le « this ») est lu avant d'être écrit ; sinon __stdcall si la
//   fonction se termine par « RET n », __cdecl si elle rend la main par un
//   simple « RET » ;
// - une fonction qui dépile ses arguments (« RET n ») en reçoit exactement
//   n octets, même si elle n'en lit qu'une partie : ses paramètres sont
//   complétés jusque-là, sans quoi ses appelants en montreraient moins
//   qu'ils n'en passent ;
// - un retour vu « void » n'est jamais enregistré : une fonction qui ne fait
//   que transmettre la valeur de son appelée (dans EAX ou ST0) passerait
//   pour ne rien rendre, et ses appelants perdraient cette valeur. Laissé
//   libre, le retour reste déduit à chaque appel.
//
// Écriture : sauvegarde dans le projet.
// @category CPDP
import ghidra.app.decompiler.DecompInterface;
import ghidra.app.decompiler.DecompileResults;
import ghidra.app.script.GhidraScript;
import ghidra.program.model.data.Undefined4DataType;
import ghidra.program.model.lang.Register;
import ghidra.program.model.listing.Function;
import ghidra.program.model.listing.Function.FunctionUpdateType;
import ghidra.program.model.listing.Instruction;
import ghidra.program.model.listing.Parameter;
import ghidra.program.model.listing.ParameterImpl;
import ghidra.program.model.pcode.HighFunctionDBUtil;
import ghidra.program.model.pcode.HighFunctionDBUtil.ReturnCommitOption;
import ghidra.program.model.symbol.SourceType;

import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.Deque;
import java.util.HashSet;
import java.util.Iterator;
import java.util.List;
import java.util.Map;
import java.util.Set;
import java.util.TreeMap;

public class CommitParams extends GhidraScript {
    @Override
    public void run() throws Exception {
        List<Function> order = bottomUp();

        DecompInterface decomp = new DecompInterface();
        decomp.openProgram(currentProgram);
        int done = 0;
        // Raison d'échec -> nombre, et la première fonction concernée.
        Map<String, Integer> reasons = new TreeMap<>();
        Map<String, String> examples = new TreeMap<>();
        for (Function f : order) {
            monitor.checkCancelled();
            String reason = commit(decomp, f);
            if (reason == null) {
                done++;
            } else {
                reasons.merge(reason, 1, Integer::sum);
                examples.putIfAbsent(reason, f.getName() + " @ " + f.getEntryPoint());
            }
        }
        decomp.dispose();

        println(done + " fonctions enregistrées sur " + order.size());
        for (Map.Entry<String, Integer> e : reasons.entrySet()) {
            println("  " + e.getValue() + " × " + e.getKey() + " (ex. " + examples.get(e.getKey()) + ")");
        }
    }

    /** Les fonctions à enregistrer, chacune après celles qu'elle appelle. */
    private List<Function> bottomUp() throws Exception {
        List<Function> order = new ArrayList<>();
        Set<Function> seen = new HashSet<>();
        for (Function root : currentProgram.getFunctionManager().getFunctions(true)) {
            if (!seen.add(root)) {
                continue;
            }
            // Parcours en profondeur sans récursion : une fonction est rangée
            // quand toutes ses appelées l'ont été (les cycles sont coupés là
            // où on y revient).
            Deque<Function> stack = new ArrayDeque<>();
            Deque<Iterator<Function>> pending = new ArrayDeque<>();
            stack.push(root);
            pending.push(root.getCalledFunctions(monitor).iterator());
            while (!stack.isEmpty()) {
                monitor.checkCancelled();
                Iterator<Function> callees = pending.peek();
                if (callees.hasNext()) {
                    Function callee = callees.next();
                    if (seen.add(callee)) {
                        stack.push(callee);
                        pending.push(callee.getCalledFunctions(monitor).iterator());
                    }
                    continue;
                }
                pending.pop();
                Function f = stack.pop();
                if (needsCommit(f)) {
                    order.add(f);
                }
            }
        }
        return order;
    }

    private static boolean needsCommit(Function f) {
        return !f.isThunk() && !f.isExternal() && f.getSignatureSource() == SourceType.DEFAULT;
    }

    /** Enregistre la signature trouvée ; rend la raison d'un échec, ou null. */
    private String commit(DecompInterface decomp, Function f) {
        int popped = poppedBytes(f);
        try {
            f.setCallingConvention(readsEcxFirst(f) ? "__thiscall" : popped > 0 ? "__stdcall" : "__cdecl");
            // Poser la convention marque la signature comme fixée, et le
            // décompilateur ne chercherait plus les paramètres : elle doit
            // rester ouverte jusqu'à l'enregistrement.
            f.setSignatureSource(SourceType.DEFAULT);
        } catch (Exception e) {
            return "convention : " + e.getMessage();
        }
        DecompileResults r = decomp.decompileFunction(f, 60, monitor);
        if (!r.decompileCompleted() || r.getHighFunction() == null) {
            return "décompilation : " + r.getErrorMessage().trim();
        }
        try {
            HighFunctionDBUtil.commitParamsToDatabase(r.getHighFunction(), true, ReturnCommitOption.COMMIT_NO_VOID, SourceType.ANALYSIS);
            if (popped > 0) {
                completeStackParams(f, popped);
            }
            return null;
        } catch (Exception e) {
            return e.getClass().getSimpleName() + " : " + e.getMessage();
        }
    }

    /** Ajoute des paramètres de 4 octets jusqu'à couvrir les n octets de « RET n ». */
    private void completeStackParams(Function f, int popped) throws Exception {
        if (f.hasCustomVariableStorage()) {
            return;
        }
        List<Parameter> params = new ArrayList<>();
        // Les paramètres sur la pile commencent après l'adresse de retour (4).
        int covered = 4;
        for (Parameter p : f.getParameters()) {
            if (p.isAutoParameter()) {
                continue;
            }
            params.add(p);
            if (p.isStackVariable()) {
                // Chaque argument occupe un emplacement de 4 octets, même un char.
                int slot = (p.getLength() + 3) / 4 * 4;
                covered = Math.max(covered, p.getStackOffset() + slot);
            }
        }
        if (covered - 4 >= popped) {
            return;
        }
        while (covered - 4 < popped) {
            params.add(new ParameterImpl("param_" + (params.size() + 1), Undefined4DataType.dataType, currentProgram));
            covered += 4;
        }
        f.updateFunction(null, null, params, FunctionUpdateType.DYNAMIC_STORAGE_FORMAL_PARAMS, true, SourceType.ANALYSIS);
    }

    /**
     * ECX est-il lu avant d'être écrit (donc reçu de l'appelant) ? Lecture des
     * instructions dans l'ordre des adresses ; le « PUSH ECX » du prologue,
     * qui réserve de la pile, ne compte pas ; un appel écrase ECX.
     */
    private boolean readsEcxFirst(Function f) {
        Register ecx = currentProgram.getRegister("ECX");
        int index = 0;
        for (Instruction ins : currentProgram.getListing().getInstructions(f.getBody(), true)) {
            boolean prologue = index++ < 3;
            String mnemonic = ins.getMnemonicString();
            if (prologue && mnemonic.equals("PUSH") && isRegister(ins.getOpObjects(0), ecx)) {
                continue;
            }
            if (ins.getFlowType().isCall() || ins.getFlowType().isTerminal()) {
                return false;
            }
            // « XOR ECX,ECX » / « SUB ECX,ECX » remettent à zéro sans lire.
            boolean clears = (mnemonic.equals("XOR") || mnemonic.equals("SUB"))
                && isRegister(ins.getOpObjects(0), ecx) && isRegister(ins.getOpObjects(1), ecx);
            if (!clears && touches(ins.getInputObjects(), ecx)) {
                return true;
            }
            if (touches(ins.getResultObjects(), ecx)) {
                return false;
            }
        }
        return false;
    }

    /** Les n octets d'arguments que la fonction dépile par « RET n » (0 sinon). */
    private int poppedBytes(Function f) {
        for (Instruction ins : currentProgram.getListing().getInstructions(f.getBody(), true)) {
            if (ins.getFlowType().isTerminal() && ins.getNumOperands() > 0 && ins.getScalar(0) != null) {
                return (int) ins.getScalar(0).getUnsignedValue();
            }
        }
        return 0;
    }

    private static boolean isRegister(Object[] operand, Register reg) {
        return operand.length == 1 && operand[0] instanceof Register r && r.getBaseRegister().equals(reg.getBaseRegister());
    }

    private static boolean touches(Object[] objects, Register reg) {
        for (Object o : objects) {
            if (o instanceof Register r && r.getBaseRegister().equals(reg.getBaseRegister())) {
                return true;
            }
        }
        return false;
    }
}
