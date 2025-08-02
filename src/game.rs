use crate::team::Team;

#[derive(Debug, Clone)]
pub struct Match {
    pub week: u32,
    pub team1: String,
    pub team2: Option<String>,
    pub result: Option<MatchResult>,
}

#[derive(Debug, Clone)]
pub enum MatchResult {
    Team1Win,
    Team2Win,
    Draw,
}


pub fn generate_schedule(teams: &[Team]) -> Vec<Match> {
    let mut schedule = Vec::new();
    let mut team_names: Vec<String> = teams.iter().map(|t| t.name.clone()).collect();

    if team_names.len() % 2 != 0 {
        team_names.push("Bye".to_string());
    }

    let num_weeks = team_names.len() - 1;
    let half_size = team_names.len() / 2;

    let mut rotating = team_names.clone();
    let fixed = rotating.remove(0);

    for week in 0..num_weeks {
        let mut matches = Vec::new();
        matches.push(Match {
            week: week as u32 + 1,
            team1: fixed.clone(),
            team2: Some(rotating[0].clone()),
            result: None,
        });

        for i in 1..half_size {
            let team1 = rotating[i].clone();
            let team2 = rotating[rotating.len() - i].clone();

            matches.push(Match {
                week: week as u32 + 1,
                team1,
                team2: Some(team2),
                result: None,
            });
        }


        rotating.rotate_right(1);

        schedule.extend(matches);
    }

    schedule
}

pub fn show_schedule(schedule: &Vec<Match>) {
    let mut current_week = 0;
    for game in schedule {
        if game.week != current_week {
            current_week = game.week;
            println!("\n📅 Week {}:", current_week);
        }

        match &game.team2 {
            Some(opponent) => println!("   🆚 {} vs {}", game.team1, opponent),
            None => println!("   💤 {} has a bye this week", game.team1),
        }
    }
}

