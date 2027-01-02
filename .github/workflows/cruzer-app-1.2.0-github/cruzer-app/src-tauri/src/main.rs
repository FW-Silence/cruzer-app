// Pas de console sous Windows
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    cruzer_lib::run()
}
