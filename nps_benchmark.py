import re
import subprocess
import sys
import time

perft_bank = [
    "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
    "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq - 0 1",
    "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8",
    "rnbqkbnr/pp1ppppp/8/2p5/4P3/5N2/PPPP1PPP/RNBQKB1R b KQkq - 1 2",
    "r3k2r/p2pqpb1/bn2pnp1/2pPN3/Pp2P3/2N2Q1p/1PPBBPPP/R3K2R w KQkq - 2 2",
]
binary_path = "./target/release/chessbot.exe"


def main():
    perft_depth = sys.argv[1]

    subprocess.run(["cargo", "build", "--release"], check=True)

    total_nodes = 0
    total_time = 0.0
    for fen in perft_bank:
        commands = f"position fen {fen}\ngo perft {perft_depth}\nquit\n"

        start = time.perf_counter()
        proc = subprocess.run(
            [binary_path], input=commands, text=True, capture_output=True, check=True
        )
        elapsed = time.perf_counter() - start
        nodes = extract_nodes(proc.stdout)

        total_nodes += nodes
        total_time += elapsed

    nps = total_nodes / total_time
    print("=====NPS BENCHMARK=====")
    print(f"Total nodes: {total_nodes:,}")
    print(f"Total time: {total_time:.3f}")
    print(f"NPS score: {nps:,.0f}")


def extract_nodes(output: str) -> int:
    pattern = r"Nodes searched:\s*(\d+)"
    matches = re.findall(pattern, output)
    return int(matches[-1])


if __name__ == "__main__":
    main()
