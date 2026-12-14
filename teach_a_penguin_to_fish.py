import subprocess
import sys
from pathlib import Path

path_to_fish = Path( "./res/benchmark/binaries/stockfish/stockfish-windows-x86-64-universal.exe" )
path_to_fish_log = Path("./log/perft_fish.log")

path_to_penguin = Path("./target/debug/chessbot.exe")
path_to_penguin_log = Path("./log/perft.log")


def main():
    fen = " ".join(sys.argv[1:])

    proc = subprocess.Popen(
        [path_to_fish],
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
    )
    commands = f"position fen {fen}\ngo perft 1\n"
    stdout, _ = proc.communicate(input=commands)
    stdout = stdout.split("\n")[5:]
    stdout = sorted(stdout)
    stdout = filter(lambda x: x != "", stdout)
    stdout = "\n".join(stdout)
    print(stdout)
    with open(path_to_fish_log, "w") as f:
        f.write(stdout)

    proc = subprocess.Popen(
        [path_to_penguin],
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
    )
    commands = f"position fen {fen}\nperft 1\n"
    stdout, _ = proc.communicate(input=commands)
    stdout = "\n".join(stdout.split("\n")[5:])
    print(stdout)

    _ = subprocess.run(["fc.exe", path_to_fish_log, path_to_penguin_log], check=False)

def run_perft():
    pass

def clean_output():
    pass



if __name__ == "__main__":
    main()
