import json
import shlex
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def test_startup_delivers_every_packaged_convention_once(tmp_path: Path) -> None:
    registry = json.loads((ROOT / "hooks/hooks.json").read_text(encoding="utf-8"))
    directory = ROOT / "standards/convention"
    delivered = []
    for group in registry["hooks"]["SessionStart"]:
        for hook in group["hooks"]:
            command = [
                word.replace("${CLAUDE_PLUGIN_ROOT}", str(ROOT))
                for word in shlex.split(hook["command"])
            ]
            result = subprocess.run(
                command,
                cwd=tmp_path,
                capture_output=True,
                text=True,
                check=True,
                timeout=10,
            )
            output = json.loads(result.stdout)["hookSpecificOutput"]
            assert output["hookEventName"] == "SessionStart"
            body = output["additionalContext"]
            # Larger individual hook responses get shortened in the native client.
            assert 0 < len(body) <= 10_000
            delivered.append(body)

    context = "\n\n".join(delivered)
    for path in directory.glob("*.md"):
        assert context.count(path.read_text(encoding="utf-8").rstrip()) == 1, path
