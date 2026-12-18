#!/bin/sh
# Runs Bogdy Menu against a simulated game (Linux, g++). Needs: a ViceHook checkout (VICEHOOK=path),
# /tmp/veh_names.txt and /tmp/kits.txt (the vehicle / ped-kit name lists; see tools/_gen_default_lists.py).
set -e
cd "$(dirname "$0")"
VICEHOOK=${VICEHOOK:-../../../vicehook}
python3 gen_native_db.py "$VICEHOOK/data/natives-1794606036.json"
g++ -std=c++17 -O1 -w -Ishim -I"$VICEHOOK/sdk/inc" -I../../src sim.cpp training_test.cpp hashspawn_test.cpp addons_test.cpp bodyshape_test.cpp dump_test.cpp ../../src/*.cpp -o sim
rm -rf run && mkdir -p run/mods/Bogdy Menu && cp -r ../../data/* run/mods/Bogdy Menu/
MENU_SIM_ROOT="$PWD/run/" ./sim
# Two sessions in a fresh trainer folder, including saved per-character lock targets.
(
training_run=$(mktemp -d)
trap 'rm -rf -- "$training_run"' 0
mkdir -p "$training_run/mods/Bogdy Menu"
cp -r ../../data/. "$training_run/mods/Bogdy Menu/"
MENU_SIM_ROOT="$training_run/" MENU_SIM_TRAINING=1 ./sim
MENU_SIM_ROOT="$training_run/" MENU_SIM_LAYER=minixs MENU_SIM_TRAINING=2 ./sim
)
# Spawn by Hash (0.12.0): every kind, the page's actions, and Recent across two sessions.
(
hash_run=$(mktemp -d)
trap 'rm -rf -- "$hash_run"' 0
mkdir -p "$hash_run/mods/Bogdy Menu"
cp -r ../../data/. "$hash_run/mods/Bogdy Menu/"
MENU_SIM_ROOT="$hash_run/" MENU_SIM_HASH=1 ./sim
MENU_SIM_ROOT="$hash_run/" MENU_SIM_LAYER=minixs MENU_SIM_HASH=2 ./sim
)
# Remember Options (0.10.3): three sessions on one Bogdy Menu folder.
rm -rf run_remember && mkdir -p run_remember/mods/Bogdy Menu && cp -r ../../data/* run_remember/mods/Bogdy Menu/
MENU_SIM_ROOT="$PWD/run_remember/" MENU_SIM_REMEMBER=1 ./sim
MENU_SIM_ROOT="$PWD/run_remember/" MENU_SIM_REMEMBER=2 ./sim
MENU_SIM_ROOT="$PWD/run_remember/" MENU_SIM_REMEMBER=3 ./sim
# Heat (0.10.3): fake police records in memory.
rm -rf run_heat && mkdir -p run_heat/mods/Bogdy Menu && cp -r ../../data/* run_heat/mods/Bogdy Menu/
MENU_SIM_ROOT="$PWD/run_heat/" MENU_SIM_HEAT=1 ./sim
# Fast Health Regeneration and Armour Vest (0.10.3).
rm -rf run_health && mkdir -p run_health/mods/Bogdy Menu && cp -r ../../data/* run_health/mods/Bogdy Menu/
MENU_SIM_ROOT="$PWD/run_health/" MENU_SIM_HEALTH=1 ./sim
# Super Jump (0.10.3).
rm -rf run_jump && mkdir -p run_jump/mods/Bogdy Menu && cp -r ../../data/* run_jump/mods/Bogdy Menu/
MENU_SIM_ROOT="$PWD/run_jump/" MENU_SIM_JUMP=1 ./sim
# Auto Drive and the 0.10.3 hotkeys.
rm -rf run_drive && mkdir -p run_drive/mods/Bogdy Menu && cp -r ../../data/* run_drive/mods/Bogdy Menu/
MENU_SIM_ROOT="$PWD/run_drive/" MENU_SIM_DRIVE=1 ./sim
# Delete Current Vehicle keeps trying (0.11.1, #112).
rm -rf run_delete && mkdir -p run_delete/mods/Bogdy Menu && cp -r ../../data/* run_delete/mods/Bogdy Menu/
MENU_SIM_ROOT="$PWD/run_delete/" MENU_SIM_DELETE=1 ./sim
# NEW tags (0.10.3): two sessions.
rm -rf run_new && mkdir -p run_new/mods/Bogdy Menu && cp -r ../../data/* run_new/mods/Bogdy Menu/
MENU_SIM_ROOT="$PWD/run_new/" MENU_SIM_NEW=1 ./sim
MENU_SIM_ROOT="$PWD/run_new/" MENU_SIM_NEW=2 ./sim
# Grip (0.10.3).
rm -rf run_grip && mkdir -p run_grip/mods/Bogdy Menu && cp -r ../../data/* run_grip/mods/Bogdy Menu/
MENU_SIM_ROOT="$PWD/run_grip/" MENU_SIM_GRIP=1 ./sim
# Vehicle Jump (0.10.3).
rm -rf run_vjump && mkdir -p run_vjump/mods/Bogdy Menu && cp -r ../../data/* run_vjump/mods/Bogdy Menu/
MENU_SIM_ROOT="$PWD/run_vjump/" MENU_SIM_VJUMP=1 ./sim
# Pad combos for every hotkey (0.11.0): two sessions.
rm -rf run_padkeys && mkdir -p run_padkeys/mods/Bogdy Menu && cp -r ../../data/* run_padkeys/mods/Bogdy Menu/
MENU_SIM_ROOT="$PWD/run_padkeys/" MENU_SIM_PADKEYS=1 ./sim
MENU_SIM_ROOT="$PWD/run_padkeys/" MENU_SIM_PADKEYS=2 ./sim
# The pad works the menu (0.10.2), and Spooner Mode on a pad: flying, looking, the object browser, rotating (0.12.0).
rm -rf run_pad && mkdir -p run_pad/mods/Bogdy Menu && cp -r ../../data/* run_pad/mods/Bogdy Menu/
MENU_SIM_ROOT="$PWD/run_pad/" MENU_SIM_PAD=1 ./sim
# Key Bindings and Reload Plugins (0.11.0, Gamen0ut's #109): two sessions.
rm -rf run_keybinds && mkdir -p run_keybinds/mods/Bogdy Menu && cp -r ../../data/* run_keybinds/mods/Bogdy Menu/
MENU_SIM_ROOT="$PWD/run_keybinds/" MENU_SIM_KEYBINDS=1 ./sim
MENU_SIM_ROOT="$PWD/run_keybinds/" MENU_SIM_KEYBINDS=2 ./sim
# The update check (0.11.0): what the servers answer, and what the menu does with it.
for m in newer:v99.0.0-alpha same:v0.11.0-alpha older:v0.10.2-alpha none: junk:latest off:v99.0.0-alpha; do
  rm -rf run_update && mkdir -p run_update/mods/Bogdy Menu && cp -r ../../data/* run_update/mods/Bogdy Menu/
  MENU_SIM_ROOT="$PWD/run_update/" MENU_SIM_UPDATE="${m%%:*}" MENU_SIM_LATEST="${m#*:}" ./sim
done
# Mod Shop, Saved Vehicles, Brake Power, versions (0.11.1).
rm -rf run_shop && mkdir -p run_shop/mods/Bogdy Menu && cp -r ../../data/* run_shop/mods/Bogdy Menu/
MENU_SIM_ROOT="$PWD/run_shop/" MENU_SIM_SHOP=1 ./sim
