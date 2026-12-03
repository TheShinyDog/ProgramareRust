use std::fs::File;
use std::io::{BufRead, BufReader};

pub trait Command {
    fn get_name(&self) -> &str;
    fn exec(&mut self, args: &[String]);
}

pub struct PingCommand {}

impl Command for PingCommand {
    fn get_name(&self) -> &str {
        "ping"
    }

    fn exec(&mut self, _args: &[String]) {
        println!("pong!");
    }
}

pub struct CountCommand {}

impl Command for CountCommand {
    fn get_name(&self) -> &str {
        "count"
    }

    fn exec(&mut self, args: &[String]) {
        println!("counted {} args", args.len());
    }
}

pub struct TimesCommand {
    pub count: usize,
}

impl Command for TimesCommand {
    fn get_name(&self) -> &str {
        "times"
    }

    fn exec(&mut self, _args: &[String]) {
        self.count += 1;
        println!("times called {} time(s)", self.count);
    }
}

pub struct SumCommand {}

impl Command for SumCommand {
    fn get_name(&self) -> &str {
        "sum"
    }

    fn exec(&mut self, args: &[String]) {
        let mut total: i64 = 0;
        for arg in args {
            match arg.parse::<i64>() {
                Ok(num) => total += num,
                Err(_) => {
                    eprintln!("Error in 'sum': '{}' is not a valid integer.", arg);
                    return;
                }
            }
        }
        println!("sum = {}", total);
    }
}

fn levenshtein(a: &str, b: &str) -> usize {
    let a_chars: Vec<char> = a.chars().collect();
    let b_chars: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b_chars.len()).collect();
    let mut curr = vec![0; b_chars.len() + 1];

    for (i, &ca) in a_chars.iter().enumerate() {
        if let Some(first) = curr.first_mut() {
            *first = i + 1;
        }
        for (j, &cb) in b_chars.iter().enumerate() {
            let cost = usize::from(ca != cb);
            let del = prev.get(j + 1).map_or(0, |&v| v) + 1;
            let ins = curr.get(j).map_or(0, |&v| v) + 1;
            let sub = prev.get(j).map_or(0, |&v| v) + cost;
            if let Some(cell) = curr.get_mut(j + 1) {
                *cell = del.min(ins).min(sub);
            }
        }
        prev.clone_from(&curr);
    }

    prev.last().map_or(0, |&v| v)
}

pub struct Terminal {
    commands: Vec<Box<dyn Command>>,
    file_path: String,
}

impl Default for Terminal {
    fn default() -> Self {
        Self::new()
    }
}

impl Terminal {
    pub fn new() -> Self {
        Self {
            commands: Vec::new(),
            file_path: String::from("commands.txt"),
        }
    }

    pub fn register(&mut self, command: Box<dyn Command>) {
        self.commands.push(command);
    }

    fn suggest_command(&self, input: &str) -> Option<String> {
        let lower_input = input.to_lowercase();
        let candidates = std::iter::once("stop").chain(self.commands.iter().map(|c| c.get_name()));

        let mut best_match: Option<(usize, String)> = None;

        for candidate in candidates {
            let lower_cand = candidate.to_lowercase();
            if lower_cand == lower_input {
                return Some(candidate.to_string());
            }

            let dist = levenshtein(&lower_input, &lower_cand);
            if dist <= 2 {
                let is_better = match &best_match {
                    Some((best_dist, _)) => dist < *best_dist,
                    None => true,
                };
                if is_better {
                    best_match = Some((dist, candidate.to_string()));
                }
            }
        }

        best_match.map(|(_, name)| name)
    }

    pub fn run(&mut self) {
        let file = match File::open(&self.file_path) {
            Ok(f) => f,
            Err(err) => {
                eprintln!("Error opening file '{}': {}", self.file_path, err);
                return;
            }
        };

        let reader = BufReader::new(file);

        for (line_idx, line_result) in reader.lines().enumerate() {
            let line = match line_result {
                Ok(content) => content,
                Err(err) => {
                    eprintln!("Error reading line {}: {}", line_idx + 1, err);
                    continue;
                }
            };

            let mut parts = line.split_whitespace();
            let cmd_name = match parts.next() {
                Some(name) => name,
                None => continue,
            };

            if cmd_name == "stop" {
                println!("Stopping execution.");
                break;
            }

            let args: Vec<String> = parts.map(String::from).collect();

            if let Some(command) = self
                .commands
                .iter_mut()
                .find(|cmd| cmd.get_name() == cmd_name)
            {
                command.exec(&args);
            } else {
                match self.suggest_command(cmd_name) {
                    Some(suggestion) => eprintln!(
                        "Error on line {}: unknown command '{}'. Did you mean '{}'?",
                        line_idx + 1,
                        cmd_name,
                        suggestion
                    ),
                    None => eprintln!(
                        "Error on line {}: unknown command '{}'.",
                        line_idx + 1,
                        cmd_name
                    ),
                }
            }
        }
    }
}

fn main() {
    let mut terminal = Terminal::new();

    terminal.register(Box::new(PingCommand {}));
    terminal.register(Box::new(CountCommand {}));
    terminal.register(Box::new(TimesCommand { count: 0 }));
    terminal.register(Box::new(SumCommand {}));

    terminal.run();
}
