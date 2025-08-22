use std::fs;
use std::path::PathBuf;
use std::io::{Write, stdin, stdout};
use std::env;

#[derive(Debug, Clone)]
struct Coffee {
    roaster: String,
    coffee: String,
    origin: String,
    process: String,
    date: String,
    brew_method: String,
    notes: String,
}

impl Coffee {
    fn clean_field(field: &str) -> String {
        field
            .replace("<br>", "")
            .replace('\n', " ")
            .trim()
            .to_string()
    }

    fn parse_date(date_str: &str) -> String {
        let cleaned = Self::clean_field(date_str);
        
        if cleaned.is_empty() || cleaned.to_lowercase() == "unknown" {
            return String::new();
        }

        // Handle different date formats
        let months = [
            ("January", "01"), ("February", "02"), ("March", "03"), 
            ("April", "04"), ("May", "05"), ("June", "06"),
            ("July", "07"), ("August", "08"), ("September", "09"), 
            ("October", "10"), ("November", "11"), ("December", "12")
        ];

        let year = if cleaned.contains("24") {
            "2024"
        } else if cleaned.contains("25") {
            "2025"
        } else {
            "2024"
        };

        for (month_name, month_num) in &months {
            if cleaned.contains(month_name) {
                let parts: Vec<&str> = cleaned.split_whitespace().collect();
                if parts.len() >= 2 {
                    if let Some(day_part) = parts.iter().find(|p| p.chars().any(|c| c.is_numeric())) {
                        let day: String = day_part.chars().filter(|c| c.is_numeric()).collect();
                        if !day.is_empty() {
                            return format!("{}-{}-{:0>2}", year, month_num, day);
                        }
                    }
                }
                return format!("{}-{}-01", year, month_num);
            }
        }

        cleaned
    }

    fn sanitize_filename(s: &str) -> String {
        s.replace('/', "-")
            .replace('\\', "-")
            .replace(':', "-")
            .replace('*', "-")
            .replace('?', "-")
            .replace('"', "-")
            .replace('<', "-")
            .replace('>', "-")
            .replace('|', "-")
            .trim()
            .to_string()
    }

    fn to_markdown(&self) -> String {
        let brew_methods = if self.brew_method.is_empty() || self.brew_method == "Unknown" {
            String::from("[]")
        } else {
            let methods: Vec<String> = self.brew_method
                .split('/')
                .map(|m| format!("\"{}\"", m.trim()))
                .collect();
            format!("[{}]", methods.join(", "))
        };

        let date_value = if self.date.is_empty() { 
            String::new()
        } else { 
            self.date.clone() 
        };

        format!(
            "---\nroaster: \"{}\"\ncoffee: \"{}\"\norigin: \"{}\"\nprocess: \"{}\"\ndate: {}\nbrew_method: {}\nnotes: \"{}\"\ntags: coffee-log\n---\n\n# {} by {}\n",
            self.roaster,
            self.coffee,
            self.origin,
            self.process,
            date_value,
            brew_methods,
            self.notes.replace("\"", "\\\""),
            self.coffee,
            self.roaster
        )
    }

    fn generate_filename(&self, index: usize) -> String {
        let date_prefix = if !self.date.is_empty() {
            self.date.clone()
        } else {
            format!("entry-{:03}", index)
        };
        
        let roaster = Self::sanitize_filename(&self.roaster);
        let coffee = Self::sanitize_filename(&self.coffee);
        
        // Include brew method for uniqueness, but handle empty/unknown cases
        let brew_method = if self.brew_method.is_empty() || self.brew_method == "Unknown" {
            String::new()
        } else {
            format!(" - {}", Self::sanitize_filename(&self.brew_method))
        };
        
        format!("{} - {} - {}{}.md", date_prefix, roaster, coffee, brew_method)
    }
}

fn parse_markdown_table(content: &str) -> Vec<Coffee> {
    let mut coffees = Vec::new();
    let lines: Vec<&str> = content.lines().collect();
    
    for line in lines.iter().skip(2) {
        if line.trim().is_empty() || !line.contains('|') {
            continue;
        }
        
        let parts: Vec<String> = line
            .split('|')
            .map(|s| s.trim().to_string())
            .collect();
        
        if parts.len() >= 8 {
            let coffee = Coffee {
                roaster: Coffee::clean_field(&parts[1]),
                coffee: Coffee::clean_field(&parts[2]),
                origin: Coffee::clean_field(&parts[3]),
                process: Coffee::clean_field(&parts[4]),
                date: Coffee::parse_date(&parts[5]),
                brew_method: Coffee::clean_field(&parts[6]),
                notes: Coffee::clean_field(&parts[7]),
            };
            
            if !coffee.roaster.is_empty() && !coffee.coffee.is_empty() {
                coffees.push(coffee);
            }
        }
    }
    
    coffees
}

fn get_user_input(prompt: &str) -> String {
    print!("{}", prompt);
    stdout().flush().unwrap();
    let mut input = String::new();
    stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}

fn create_coffee_interactively() -> Coffee {
    println!("\nEnter coffee details:");
    
    let roaster = get_user_input("Roaster: ");
    let coffee = get_user_input("Coffee name: ");
    let origin = get_user_input("Origin: ");
    let process = get_user_input("Process: ");
    let date = get_user_input("Date (e.g., 'January 15, 2024' or leave empty): ");
    let brew_method = get_user_input("Brew method(s) (e.g., 'V60/Chemex' or leave empty): ");
    let notes = get_user_input("Notes (optional): ");
    
    Coffee {
        roaster: Coffee::clean_field(&roaster),
        coffee: Coffee::clean_field(&coffee),
        origin: Coffee::clean_field(&origin),
        process: Coffee::clean_field(&process),
        date: Coffee::parse_date(&date),
        brew_method: Coffee::clean_field(&brew_method),
        notes: Coffee::clean_field(&notes),
    }
}

fn get_output_path() -> PathBuf {
    let home_dir = env::var("HOME").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(home_dir)
        .join("Documents")
        .join("Obsidian Vault")
        .join("Coffee")
        .join("Coffee List")
}

fn ensure_output_directory(output_path: &PathBuf) -> std::io::Result<()> {
    if !output_path.exists() {
        fs::create_dir_all(output_path)?;
        println!("Created directory: {}", output_path.display());
    }
    Ok(())
}

fn run_backfill() -> std::io::Result<()> {
    let input_file = "coffee_table.md";
    
    let content = match fs::read_to_string(input_file) {
        Ok(content) => content,
        Err(e) => {
            eprintln!("Error reading file: {}", e);
            eprintln!("Make sure 'coffee_table.md' exists in the current directory");
            eprintln!("and contains your markdown table.");
            return Err(e);
        }
    };

    println!("Parsing markdown table...");
    let coffees = parse_markdown_table(&content);
    println!("Found {} coffee entries\n", coffees.len());

    let output_path = get_output_path();
    ensure_output_directory(&output_path)?;

    println!("Generating markdown files...\n");
    
    for (index, coffee) in coffees.iter().enumerate() {
        let filename = coffee.generate_filename(index + 1);
        let filepath = output_path.join(&filename);
        
        let mut file = fs::File::create(&filepath)?;
        file.write_all(coffee.to_markdown().as_bytes())?;
        
        println!("   {}", filename);
    }

    println!("\nSuccess! Created {} coffee files in '{}'", coffees.len(), output_path.display());
    Ok(())
}

fn run_manual_entry() -> std::io::Result<()> {
    let coffee = create_coffee_interactively();
    
    let output_path = get_output_path();
    ensure_output_directory(&output_path)?;
    
    let filename = coffee.generate_filename(1);
    let filepath = output_path.join(&filename);
    
    let mut file = fs::File::create(&filepath)?;
    file.write_all(coffee.to_markdown().as_bytes())?;
    
    println!("\nSuccess! Created coffee file: {}", filename);
    println!("Location: {}", filepath.display());
    
    Ok(())
}

fn main() -> std::io::Result<()> {
    println!("Coffee Parser v1.0");
    println!("==================\n");
    
    println!("Choose an option:");
    println!("1. Run backfill from markdown file");
    println!("2. Enter a coffee manually");
    
    let choice = get_user_input("\nEnter your choice (1 or 2): ");
    
    match choice.as_str() {
        "1" => {
            println!("\nRunning backfill mode...\n");
            run_backfill()?;
        },
        "2" => {
            println!("\nRunning manual entry mode...");
            run_manual_entry()?;
        },
        _ => {
            println!("Invalid choice. Please run the program again and select 1 or 2.");
            return Ok(());
        }
    }

    Ok(())
}
