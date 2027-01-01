import subprocess


def main():
    subprocess.run(["cargo", "build", "--release"], check=True)

    cmd = r'cargo build --release; cutechess-cli -engine conf="Adelie Hard" -engine conf="Stockfish" option.UCI_LimitStrength=true option.UCI_Elo=2000 -each proto=uci tc=4+0.25 -rounds 32 -games 2 -repeat -pgnout .\saves\match_results_ultrabullet.pgn -concurrency 8'

    subprocess.run(cmd, shell=True, check=True)


if __name__ == "__main__":
    main()
