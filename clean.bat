@echo on

del profile.json.gz
del profile.kernel.etl

if "%1"=="--full" cargo clean
if "%1"=="--hist" (
	type nul > "saves\match_results.pgn"
	type nul > "saves\match_results_ultrabullet.pgn"
)
if "%1"=="--all" (
	cargo clean
	type nul > "saves\match_results.pgn"
	type nul > "saves\match_results_ultrabullet.pgn"
)
