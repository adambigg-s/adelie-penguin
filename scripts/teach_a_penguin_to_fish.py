import difflib
import subprocess
import sys
import time
from pathlib import Path

path_to_fish = Path(
    "./res/benchmark/binaries/stockfish/stockfish-windows-x86-64-universal.exe"
)
path_to_fish_log = Path("./log/perft_fish.perft")

path_to_penguin = Path("./target/release/chessbot.exe")
path_to_penguin_log = Path("./log/perft_penguin.perft")


def main():
    perft_depth = sys.argv[1]
    fen = " ".join(sys.argv[2:])

    fish = run_perft(path_to_fish, fen, perft_depth)
    cleaned = clean_output(fish)
    with open(path_to_fish_log, "w") as fl:
        fl.write(cleaned)

    time.sleep(0.25)

    penguin = run_perft(path_to_penguin, fen, perft_depth)
    cleaned = clean_output(penguin)
    with open(path_to_penguin_log, "w") as fl:
        fl.write(cleaned)

    print("=================")
    print("PERFT DIFFERENCES")
    print("=================")
    compare_files(path_to_penguin_log, path_to_fish_log)


def run_perft(path: Path, fen: str, depth: int):
    proc = subprocess.Popen(
        [path],
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
        shell=False,
    )
    commands = f"position fen {fen}\ngo perft {depth}\nquit\n"
    stdout, stderr = proc.communicate(input=commands)
    if stderr != "":
        print(stderr)
    return stdout


def clean_output(st: str):
    lines = st.split("\n")
    lines.sort()
    out = ""
    for line in lines:
        if line.strip() != "" and not line.startswith(
            ("info", "id", "Stockfish", "Adelie")
        ):
            out += line + "\n"
    return out


def compare_files(a: Path, b: Path):
    with open(a, "r") as f1, open(b, "r") as f2:
        file1 = f1.readlines()
        file2 = f2.readlines()

    diff = difflib.unified_diff(
        file1, file2, fromfile=str(a), tofile=str(b), lineterm="\n"
    )

    diff = list(diff)
    if not diff:
        print("Files are identical")
    else:
        sys.stdout.writelines(diff)


if __name__ == "__main__":
    main()
