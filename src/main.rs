mod team;
mod game;

use crate::team::Team;
use crate::game::{Match, generate_schedule, show_schedule};
use text_io::read;

fn register_team(v: &mut Vec<Team>) {
    println!("🔹 Enter your team name: ");
    let name: String = read!();
    if v.iter().any(|t| t.name == name) {
        println!("⚠️ Team '{}' already exists.", name);
    } else {
        v.push(Team::new(&name));
        println!("✅ Team '{}' registered!", name);
    }
}

fn delete_team(v: &mut Vec<Team>) {
    println!("🗑️ Enter the name of the team to delete: ");
    let name: String = read!();
    let len_before = v.len();
    v.retain(|t| t.name != name);
    if v.len() < len_before {
        println!("✅ Team '{}' deleted.", name);
    } else {
        println!("❌ Team '{}' not found.", name);
    }
}

fn record_match_result(v: &mut Vec<Team>) {
    println!("🏁 Enter the first team name: ");
    let name1: String = read!();
    println!("🏁 Enter the second team name: ");
    let name2: String = read!();
    println!("🎯 Enter the result (1 - team1 wins, 2 - team2 wins, 0 - draw): ");
    let result: u8 = read!();

    let index1 = v.iter().position(|t| t.name == name1);
    let index2 = v.iter().position(|t| t.name == name2);

    match (index1, index2) {
        (Some(i1), Some(i2)) if i1 != i2 => {
            let (team1, team2) = if i1 < i2 {
                let (left, right) = v.split_at_mut(i2);
                (&mut left[i1], &mut right[0])
            } else {
                let (left, right) = v.split_at_mut(i1);
                (&mut right[0], &mut left[i2])
            };

            match result {
                1 => {
                    team1.record_win();
                    team2.record_losses();
                }
                2 => {
                    team2.record_win();
                    team1.record_losses();
                }
                0 => {
                    team1.record_draw();
                    team2.record_draw();
                }
                _ => println!("❌ Invalid result."),
            }
        }
        (Some(_), Some(_)) => println!("⚠️ A team cannot play against itself."),
        (None, _) => println!("❌ Team '{}' not found.", name1),
        (_, None) => println!("❌ Team '{}' not found.", name2),
    }
}

fn main() {
    let mut teams: Vec<Team> = Vec::new();
    let mut schedule: Vec<Match> = Vec::new();

    loop {
        println!("\n🏆 Sport Tournament Manager");
        println!("1️⃣  Register a new team");
        println!("2️⃣  Delete a team");
        println!("3️⃣  Record match result");
        println!("4️⃣  Show ranking table");
        println!("5️⃣  Show team details");
        println!("6️⃣  Generate match schedule");
        println!("7️⃣  Show match schedule");
        println!("8️⃣  Save to file");
        println!("9️⃣  Load from file");
        println!("0️⃣  Exit");

        println!("➡️ Enter your choice: ");
        let choice: u8 = read!();

        match choice {
            1 => register_team(&mut teams),
            2 => delete_team(&mut teams),
            3 => record_match_result(&mut teams),
            4 => Team::show_ranking_table(&teams),
            5 => {
                println!("🔎 Enter team name:");
                let name: String = read!();
                Team::show_team_details(&teams, &name);
            }
            6 => {
                schedule = generate_schedule(&teams);
                println!("✅ Schedule generated!");
            }
            7 => show_schedule(&schedule),
            8 => Team::save_to_file(&teams),
            9 => Team::load_from_file(),
            0 => {
                println!("👋 Exiting... Goodbye!");
                break;
            }
            _ => println!("❌ Invalid choice. Try again."),
        }
    }
}
