use clap::Parser;

// ANSI colour codes.
const RED: &str = "\u{1b}[1;31m";
const GREEN: &str = "\u{1b}[1;32m";
const YELLOW: &str = "\u{1b}[1;93m";
const RESET: &str = "\u{1b}[0m";

/// Cancellation Pool dice roller
///
/// In Cancellation Pool systems, there are two opposing pools of six-sided dice.
/// The highest number across all dice in the Action pool decides the outcome:
///
/// 6:   Full Success
/// 4-5: Partial Success
/// 1-3: Failure
///
/// The dice in the Danger pool cancel out matching Action dice one-for-one,
/// removing them from the final outcome calculation.
///
/// This program implements the additional Boon and Botch variants.
///
/// * On a full success, additional sixes are counted as Boons, providing an
///   extra benefit (or "critical success") per boon.
/// * On a failure, if all Action dice are cancelled out or the highest remaining
///   is a one, this is a Botch, or a "critical failure".
///
#[derive(Parser)]
#[command(verbatim_doc_comment)]
struct Args {
    /// How many action dice
    #[arg(value_parser = clap::value_parser!(u8).range(1..))]
    actions: u8,

    /// How many danger dice
    #[arg(default_value = "0")]
    danger: u8,

    /// Do not track Botches; treat them as normal failures
    #[arg(short = 'b', long)]
    no_botch: bool,

    /// Do not track Boons; treat them as normal successes
    #[arg(short = 'B', long)]
    no_boon: bool,
}

/// Roll N six-sided dice.
fn roll(num: usize) -> Vec<u8> {
    let mut rolls = Vec::with_capacity(num);

    for _ in 0..num {
        let die = rand::random_range(1..=6);
        rolls.push(die);
    }

    rolls
}

fn main() {
    let args = Args::parse();

    // Roll dice.
    let action_rolls = roll(args.actions.into());
    let danger_rolls = roll(args.danger.into());

    // Track which ones were cancelled, which uncancelled action is the highest, and how many
    // uncancelled sixes there are.
    let mut cancelled_actions = vec![false; action_rolls.len()];
    let mut cancelled_danger = vec![false; danger_rolls.len()];
    let mut highest_index: Option<usize> = None;
    let mut sixes: usize = 0;

    for (i, action) in action_rolls.iter().enumerate() {
        // Check cancellation.
        let mut is_cancelled = false;
        for (j, danger) in danger_rolls.iter().enumerate() {
            if action == danger && !cancelled_danger[j] {
                cancelled_actions[i] = true;
                cancelled_danger[j] = true;
                is_cancelled = true;
                break;
            }
        }
        if !is_cancelled {
            // Check if this is the highest uncancelled action.
            highest_index = match highest_index {
                None => Some(i),
                Some(other) => Some(
                    if *action > action_rolls[other] {
                        i
                    } else {
                        other
                    }
                ),
            };
            // Add up sixes.
            if *action == 6 {
                sixes += 1;
            }
        }
    }

    // Calculate overall outcome.
    let highest_roll = highest_index.map(|i| action_rolls[i]).unwrap_or(1);
    let success = highest_roll > 3;

    let outcome = match highest_roll {
        1 if !args.no_botch => format!("{RED}botch{RESET}"),
        1..=3 => format!("{RED}failure{RESET}"),
        4..=5 => format!("{YELLOW}partial success{RESET}"),
        6 => {
            let boons = if args.no_boon {
                "".to_string()
            } else {
                match sixes {
                    1 => "".to_string(),
                    2 => " (with 1 boon!)".to_string(),
                    _ => format!(" (with {} boons!)", sixes - 1),
                }
            };
            format!("{GREEN}full success{boons}{RESET}")
        }
        _ => unreachable!(),
    };

    // Print output.
    //
    // Cancelled dice show as red. The highest action die is highlighted, as are any boons. This
    // highlight is green for an overall success and yellow for an overall failure. "Irrelevant"
    // dice show up in the normal colour.
    print!("Actions:");
    for (i, action) in action_rolls.iter().enumerate() {
        if cancelled_actions[i] {
            print!("{RED}");
        } else if highest_index == Some(i) || (*action == 6 && !args.no_boon) {
            if success {
                print!("{GREEN}");
            } else {
                print!("{YELLOW}");
            }
        } else {
            print!("{RESET}");
        }
        print!(" {action}");
    }
    println!("{RESET}");

    // Cancelling dice show as red, otherwise default.
    if danger_rolls.len() > 0 {
        print!(" Danger:");
        for (i, danger) in danger_rolls.iter().enumerate() {
            if cancelled_danger[i] {
                print!("{RED}");
            } else {
                print!("{RESET}");
            }
            print!(" {danger}");
        }
        println!("{RESET}");
    }

    println!("\nOutcome: {outcome}");
}
