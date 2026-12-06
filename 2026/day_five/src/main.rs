use std::env;
use std::fs::File;
use std::collections::HashSet;
use std::io::{prelude::*, BufReader};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Button {
    Const(u8),
    Mult(u8),
    Div(u8),
    Map(u8, u8),
    Oct,
    Bksp,
}

impl Button {
    fn op(&self, val: u32) -> u32 {
        match self {
            Button::Const(num) => val * 10 + (*num as u32),
            Button::Mult(num) => val * (*num as u32),
            Button::Div(num) => ((val as f64) / (*num as f64)).floor() as u32,
            Button::Map(old, new) => val.to_string().replace(&(old.to_string()), &(new.to_string())).parse::<u32>().unwrap(),
            Button::Oct => format!("{:o}", val).parse::<u32>().unwrap(),
            Button::Bksp => val / 10,
        }
    }
}

fn parse_input(file_path: &str) -> Vec<Button>{
    let file = File::open(file_path).unwrap();
    let mut reader = BufReader::new(file);
    let mut content = String::new();
    reader.read_to_string(&mut content).unwrap();

    let digit = |byte: &u8| -> u8 {
        match byte {
            b'0'..=b'9' => byte - b'0',
            _ => panic!("Unknown digit {}", *byte as char),
        }
    };

    content.split(" ").map(|part|{
        match part.as_bytes() {
            [b'[', val, b']'] => Button::Const(digit(val)),
            [b'[', b'*', val, b']'] => Button::Mult(digit(val)),
            [b'[', b'/', val, b']'] => Button::Div(digit(val)),
            [b'[', from, b'-', b'>', to, b']'] => Button::Map(digit(from), digit(to)),
            [b'[', b'o', b'c', b't', b']'] => Button::Oct,
            [b'[', b'b', b'k', b's', b'p', b']'] => Button::Bksp,
            _ => panic!("Unknown combination {}", part)
        }
    }).collect()
}

fn solution_star_one(btns: &[Button]) -> u32 {
    let mut seen: HashSet<u32> = HashSet::new();

    btns.iter()
    .for_each(|bt1| {
        btns.iter().for_each(|bt2|{
            btns.iter().for_each(|bt3|{
                seen.insert(bt3.op(bt2.op(bt1.op(0))));
            });
        });
    });

    seen.iter().sum::<u32>()
}

fn step_button(btn: &Button, val: u32, btns: &[Button], seen: &mut HashSet<u32>){
    let new_val = btn.op(val);
    if new_val > 9999 {
        return;
    }

    if !seen.insert(new_val){
        return;
    }

    btns.iter().for_each(|new_btn|{
        step_button(new_btn, new_val, btns, seen);
    });
}

fn solution_star_two(btns: &[Button]) -> u32 {
    let mut seen: HashSet<u32> = HashSet::new();
    btns.iter().for_each(|btn|{
        step_button(btn, 0, btns, &mut seen);
    });
    seen.iter().sum()
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let buttons = parse_input(args.get(1).unwrap());

    // Star one
    let star_one = solution_star_one(&buttons);
    println!("Solution Star One: {}", star_one);

    // Star two
    let star_two = solution_star_two(&buttons);
    println!("Solution Star Two: {}", star_two);
}
