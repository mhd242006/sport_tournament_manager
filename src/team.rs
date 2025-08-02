use serde::{Serialize, Deserialize};
use serde_json;


#[derive(Debug, Clone,Serialize, Deserialize)]
pub struct Team {
    pub name: String,
    pub played: u32,
    pub wins: u32,
    pub losses: u32,
    pub draws: u32,
    pub points: u32,
}

impl Team {
    pub fn new(name: &str) -> Self {
        Team {
            name: name.to_string(),
            played: 0,
            wins: 0,
            losses: 0,
            draws: 0,
            points: 0,
        }
    }

    pub fn summary(&self) -> String {
        format!(
            "{} - {} wins, {} draws, {} losses",
            self.name, self.wins, self.draws, self.losses
        )
    }

    pub fn record_win(&mut self) {
        self.wins += 1;
    }

    pub fn record_draw(&mut self) {
        self.draws += 1;
    }

    pub fn record_losses(&mut self) {
        self.losses += 1;
    }

    pub fn score(&self) -> u32 {
        self.wins * 3 + self.draws
    }

    pub fn show_ranking_table(v: &Vec<Team>){
        let mut sorted_teams = v.clone();
        sorted_teams.sort_by(|a, b| b.points.cmp(&a.points));
        for (index,team) in sorted_teams.iter().enumerate() {
            println!(
                "{:>2}. {:<15} | Played: {:<2} | Wins: {:<2}",
                index + 1,
                team.name,
                team.played,
                team.wins
            );
        }
    }

    pub fn show_team_details(v: &Vec<Team>,name: &str){
        let found = v.iter().find(|x| x.name == name);
        if let Some(team) = found {
            println!("{}\t{}\t{}\t{}\t{}\t{}",team.name,team.played,team.wins,team.draws,team.losses,team.points);
        }
        else {
            println!("The team '{}' does not exist", name);
        }
    }

    pub fn save_to_file(v: &Vec<Team>) {
        let team_json=serde_json::to_string_pretty(&v).expect("JSON serialization failed");
        std::fs::write("teams.json", team_json).expect("Unable to write file");
    }

    pub fn load_from_file() {
        let teams_json = std::fs::read_to_string("teams.json").expect("File not found");
        let teams: Vec<Team> = serde_json::from_str(&teams_json).expect("Failed to parse JSON");
        for team in teams {
            println!("{:?}", team);
        }
    }

    pub fn delete_a_team(v: &mut Vec<Team>,name: &str) {
        let before=v.len();
        v.retain(|x| x.name != name);
        let after=v.len();

        if before != after {
            println!("Team removed successfully");
        }
        else {
            println!("Team '{}' does not exist", name);
        }
    }
}
