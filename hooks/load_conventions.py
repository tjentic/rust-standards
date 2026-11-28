"""Supply a group of complete conventions from this installed plugin."""

import json
import sys
from pathlib import Path


def main() -> None:
    directory = Path(__file__).resolve().parents[1] / "standards" / "convention"
    texts = [
        (directory / f"{name}.md").read_text(encoding="utf-8").rstrip()
        for name in sys.argv[1:]
    ]
    print(
        json.dumps(
            {
                "hookSpecificOutput": {
                    "hookEventName": "SessionStart",
                    "additionalContext": "\n\n".join(texts),
                }
            }
        )
    )


if __name__ == "__main__":
    main()
