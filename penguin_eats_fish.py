import subprocess


def main():
    subprocess.run(["cargo", "build", "--release"], check=True)

    # cmd = 'cutechess-cli -engine conf="Adelie Hard" -engine conf="Stockfish Easy" -each proto=uci tc=180 -rounds 8 -games 2 -repeat -pgnout ./saves/match_results.pgn'
    # cmd = 'cutechess-cli -engine conf="Adelie Hard" -engine conf="Fairy Stockfish" option.UCI_LimitStrength=true option.UCI_Elo=500 -each proto=uci tc=120 -rounds 4 -games 2 -repeat -pgnout .\saves\match_results.pgn -debug all'
    cmd = r'cargo build --release; cutechess-cli -engine conf="Adelie Hard" -engine conf="Stockfish" option.UCI_LimitStrength=true option.UCI_Elo=1450 -each proto=uci tc=4+0.25 -rounds 16 -games 2 -repeat -pgnout .\saves\match_results_ultrabullet.pgn -concurrency 10'
    subprocess.run(cmd, shell=True, check=True)


if __name__ == "__main__":
    main()
