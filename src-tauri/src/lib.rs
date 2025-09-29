mod grid;

use grid::Grid;
use grid::Point;
use once_cell::sync::Lazy;
use std::sync::Mutex;
use tauri::{Emitter, Runtime};
use grid::Agent;
use crate::grid::Street;

static GRID: Lazy<Mutex<Grid>> = Lazy::new(|| Mutex::new(Grid::new(100, 100)));

// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    GRID.lock().unwrap().add_street(Street {
        points: vec![
            Point::new(1, 1),
            Point::new(1, 4),
            Point::new(3, 5),
            Point::new(5, 6),
            Point::new(6, 9),
            Point::new(8, 15),
            Point::new(10, 20),
            Point::new(11, 22),
            Point::new(15, 24),
            Point::new(20, 26),
            Point::new(30, 30),
            Point::new(40, 34),
            Point::new(45, 36),
            Point::new(48, 38),
            Point::new(50, 40),
            Point::new(52, 44),
            Point::new(55, 48),
            Point::new(60, 55),
            Point::new(65, 63),
            Point::new(71, 70),
            Point::new(73, 74),
            Point::new(74, 79),
            Point::new(74, 81),
            Point::new(74, 86),
            Point::new(75, 91),
            Point::new(77, 95),
        ]
    });
    GRID.lock().unwrap().add_street(Street {
        points: vec![
            Point::new(30, 30),
            Point::new(34, 35),
            Point::new(36, 39),
            Point::new(37, 44),
            Point::new(37, 49),
            Point::new(36, 53),
            Point::new(34, 56),
            Point::new(32, 57),
            Point::new(30, 59),
            Point::new(28, 62),
            Point::new(27, 66),
            Point::new(28, 69),
            Point::new(29, 70),
            Point::new(31, 71),
            Point::new(34, 72),
            Point::new(38, 73),
            Point::new(44, 74),
            Point::new(52, 75),
            Point::new(56, 76),
            Point::new(60, 78),
            Point::new(64, 80),
            Point::new(69, 81),
            Point::new(73, 81),
            Point::new(74, 81),
        ]
    });

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![greet, get_grid, get_agents, start_agent])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

// #[tauri::command]
// fn put_point_on_grid(coord: &str) -> Vec<Point> {
//
//     let parts: Vec<&str> = coord.split(".").collect();
//     let (x, y) = {(
//         parts[0].parse().unwrap(),
//         parts[1].parse().unwrap()
//     )};
//
//     let mut grid = GRID.lock().unwrap();
//
//     grid.put(x, y);
//     println!("{}", grid);
//     grid.clone().points
// }

// fn populate_grid(amount: i32) {
//     let mut grid = Grid::new(10, 10);
//     grid.populate_rng(amount);
//     println!("{}", grid);
// }

#[tauri::command]
fn get_grid() -> Grid {
    GRID.lock().unwrap().clone()
}

#[tauri::command]
fn get_agents() -> Vec<Agent> {
    GRID.lock().unwrap().agents.clone()
}

#[tauri::command]
async fn start_agent<R: Runtime>(window: tauri::Window<R>) {

    let mut agent = Agent { position: Point::new(1, 1) };

    // agent.go_to(Point::new(1, 4));
    let street_points = GRID.lock().unwrap().streets[0].points.clone();
    for i in 0..street_points.len() {
        let new_pos = &street_points[i];
        agent.go_to(new_pos.clone());

        window.emit("move_agent", &agent).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(300));
    }
}
