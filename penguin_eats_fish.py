import subprocess


def main():
    cmd = 'cutechess-cli -engine conf="Adelie" -engine conf="Stockfish" -each proto=uci tc=10 -rounds 3 -games 2 -repeat -pgnout ./saves/match_results.pgn'
    subprocess.run(cmd, shell=True, check=True)


if __name__ == "__main__":
    main()
