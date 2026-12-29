// Annote les helpers compilateur/moteur dont le décompilateur de Ghidra cache
// ou invente les arguments, pour que le pseudo-C des combattants devienne
// lisible et fidèle. Corrections posées une fois pour toutes sur le projet
// (écriture, sauvegarde) :
//   - FUN_008cf5cc = ftol (MSVC) : float→int64, l'opérande est sur ST0 (pile
//     x87) et n'apparaissait pas ; on lui déclare un paramètre float10 en ST0.
//   - FUN_008cf6fd = rand() du jeu (LCG seed*0x343fd + 0x269ec3) : 0 argument ;
//     Ghidra lui inventait des arguments (registres résiduels). On force 0 param.
//   - FUN_008cfab4 / FUN_008cfb64 / FUN_008cf944 = cos / sin / sqrt de la
//     bibliothèque C : double(double), rendu dans ST0. Ils lisent leur
//     argument par un pointeur sur la pile (LEA EDX,[ESP+4]), que le
//     décompilateur ne suit pas : sans prototype, l'angle passé par
//     cosf_deg / sinf_deg disparaît, comme les coordonnées passées à la
//     distance FUN_004135a0 (sqrt((x1-x2)² + (y1-y2)²)).
// On les renomme aussi pour que les décompilations suivantes se lisent seules.
// À lancer avant CommitParams, qui garde ces prototypes.
// @category CPDP
import ghidra.app.script.GhidraScript;
import ghidra.program.model.data.DoubleDataType;
import ghidra.program.model.data.LongDoubleDataType;
import ghidra.program.model.data.LongLongDataType;
import ghidra.program.model.data.UnsignedShortDataType;
import ghidra.program.model.lang.Register;
import ghidra.program.model.listing.Function;
import ghidra.program.model.listing.Function.FunctionUpdateType;
import ghidra.program.model.listing.ParameterImpl;
import ghidra.program.model.listing.ReturnParameterImpl;
import ghidra.program.model.listing.Variable;
import ghidra.program.model.symbol.SourceType;

import java.util.Collections;
import java.util.List;

public class SetHelpers extends GhidraScript {
    @Override
    public void run() throws Exception {
        Register st0 = currentProgram.getRegister("ST0");

        // ftol : float10 (ST0) -> longlong
        Function ftol = getFunctionAt(toAddr(0x008cf5ccL));
        if (ftol != null) {
            ftol.setCustomVariableStorage(true);
            Variable ret = new ReturnParameterImpl(LongLongDataType.dataType, currentProgram);
            ParameterImpl p = new ParameterImpl("v", LongDoubleDataType.dataType, st0, currentProgram);
            ftol.updateFunction(null, ret, List.of(p), FunctionUpdateType.CUSTOM_STORAGE, true, SourceType.USER_DEFINED);
            ftol.setName("ftol", SourceType.USER_DEFINED);
            println("// ftol @008cf5cc : longlong(float10 ST0)");
        }

        // game_rand : () -> ushort, 0 argument (coupe les faux arguments inventés)
        Function rnd = getFunctionAt(toAddr(0x008cf6fdL));
        if (rnd != null) {
            rnd.setCustomVariableStorage(false);
            Variable ret = new ReturnParameterImpl(UnsignedShortDataType.dataType, currentProgram);
            rnd.updateFunction(null, ret, Collections.emptyList(), FunctionUpdateType.DYNAMIC_STORAGE_FORMAL_PARAMS, true, SourceType.USER_DEFINED);
            rnd.setName("game_rand", SourceType.USER_DEFINED);
            println("// game_rand @008cf6fd : ushort(void)");
        }

        // cos / sin / sqrt de la bibliothèque C : double(double), __cdecl.
        declareMath(0x008cfab4L, "cos");
        declareMath(0x008cfb64L, "sin");
        declareMath(0x008cf944L, "sqrt");
    }

    private void declareMath(long address, String name) throws Exception {
        Function f = getFunctionAt(toAddr(address));
        if (f == null) {
            return;
        }
        f.setCustomVariableStorage(false);
        Variable ret = new ReturnParameterImpl(DoubleDataType.dataType, currentProgram);
        ParameterImpl x = new ParameterImpl("x", DoubleDataType.dataType, currentProgram);
        f.updateFunction("__cdecl", ret, List.of(x), FunctionUpdateType.DYNAMIC_STORAGE_FORMAL_PARAMS, true, SourceType.USER_DEFINED);
        f.setName(name, SourceType.USER_DEFINED);
        println("// " + name + " @" + f.getEntryPoint() + " : double(double)");
    }
}
