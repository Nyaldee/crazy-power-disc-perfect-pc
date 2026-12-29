// Réécrit les fichiers de decompiled\ décrits par Tools\decompiled.txt, en un
// seul passage de Ghidra : chaque ligne « nom mode adresses... » est confiée
// à DecompileAt.java (mode at) ou à DecompileRefsTo.java (mode refs).
// Arguments : le manifeste ; le dossier de sortie.
// Lecture seule ; rien n'est exécuté.
// @category CPDP

import ghidra.app.script.GhidraScript;

import java.io.File;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.util.List;

public class ExportManifest extends GhidraScript {
    @Override
    protected void run() throws Exception {
        String[] args = getScriptArgs();
        if (args.length != 2) {
            printerr("Arguments : le manifeste, puis le dossier de sortie.");
            return;
        }
        File out = new File(args[1]);
        out.mkdirs();
        List<String> lines = Files.readAllLines(new File(args[0]).toPath(), StandardCharsets.UTF_8);
        int files = 0;
        for (int n = 0; n < lines.size(); n++) {
            String line = lines.get(n).replaceFirst("#.*", "").trim();
            if (line.isEmpty()) {
                continue;
            }
            String[] words = line.split("\\s+");
            String script = words.length < 3 ? null
                : words[1].equals("at") ? "DecompileAt.java"
                : words[1].equals("refs") ? "DecompileRefsTo.java"
                : null;
            if (script == null) {
                printerr(args[0] + ", ligne " + (n + 1) + " : attendu « nom at|refs adresses... »");
                return;
            }
            String[] scriptArgs = new String[words.length - 1];
            scriptArgs[0] = new File(out, words[0]).getPath();
            System.arraycopy(words, 2, scriptArgs, 1, words.length - 2);
            runScript(script, scriptArgs);
            files++;
        }
        println("exporté : " + files + " fichiers dans " + out);
    }
}
