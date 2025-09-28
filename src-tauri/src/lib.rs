mod grid;

use grid::Grid;
use grid::Point;
use once_cell::sync::Lazy;
use std::sync::Mutex;

static GRID: Lazy<Mutex<Grid>> = Lazy::new(|| Mutex::new(Grid::new(100, 100)));

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![greet, put_point_on_grid, get_grid])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

#[tauri::command]
fn put_point_on_grid(coord: &str) -> Vec<Point> {

    let parts: Vec<&str> = coord.split(".").collect();
    let (x, y) = {(
        parts[0].parse().unwrap(),
        parts[1].parse().unwrap()
    )};

    let mut grid = GRID.lock().unwrap();

    grid.put(x, y);
    println!("{}", grid);
    grid.clone().points
}

fn populate_grid(amount: i32) {
    let mut grid = Grid::new(10, 10);
    grid.populate_rng(amount);
    println!("{}", grid);
}

#[tauri::command]
fn get_grid() -> Grid {
    GRID.lock().unwrap().clone()
}
