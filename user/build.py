from pathlib import Path
import subprocess

base_address = 0x80400000
step = 0x20000
linker = Path("src/linker.ld")

apps = sorted(Path("src/bin").glob("*.rs"))
original = linker.read_text()

subprocess.run(["cargo", "clean"], check=True)

try:
    for app_id, app in enumerate(apps):
        address = base_address + step * app_id

        linker.write_text(
            original.replace(hex(base_address), hex(address))
        )

        subprocess.run(
            ["cargo", "build", "--bin", app.stem, "--release"],
            check=True
        )

        print(
            f"[build.py] application {app.stem} "
            f"start with address {hex(address)}",
            flush=True
        )
finally:
    linker.write_text(original)
