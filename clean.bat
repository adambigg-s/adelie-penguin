@echo on

del profile.json.gz
del profile.kernel.etl
del saves\match_results.pgn

if "%1"=="--full" cargo clean
