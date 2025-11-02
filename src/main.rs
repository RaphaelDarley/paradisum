use std::{
    env::{self, Args},
    fs,
    io::{Read, stdin},
};

#[expect(non_snake_case)]
struct Interpreter {
    data: Vec<BalancedSept>,
    program: Vec<Instruction>,
    data_idx: usize,
    program_idx: isize,
    God: BalancedSept,
}

impl Interpreter {
    pub fn new(program: &str) -> Option<Self> {
        let mut program_acc = Vec::new();

        for inst in program.chars().map(Instruction::parse) {
            program_acc.push(inst?);
        }
        Some(Interpreter {
            data: vec![BalancedSept(0)],
            program: program_acc,
            data_idx: 0,
            program_idx: 0,
            God: BalancedSept(0),
        })
    }

    pub fn step(&mut self) -> bool {
        if self.program_idx >= self.program.len() as isize || self.program_idx < 0 {
            return false;
        };

        match self.program[self.program_idx as usize] {
            Instruction::Pray => self.God = self.data[self.data_idx],
            Instruction::RecieveWisdom => {
                let new = self.data[self.data_idx].add(&self.God);
                // println!("new: {}", new.0);
                self.data[self.data_idx] = new;
            }
            Instruction::Listen => {
                let mut acc: i8 = 1;
                let mut stdin = stdin().lock();
                let mut byte = [0];
                stdin.read_exact(&mut byte).unwrap();
                if byte == [b'-'] {
                    acc *= -1;
                    stdin.read_exact(&mut byte).unwrap();
                }

                acc *= (byte[0] - b'0') as i8;
                self.data[self.data_idx] = self.data[self.data_idx].add(&BalancedSept(acc))
            }
            Instruction::Minister => print!("{}", self.data[self.data_idx].0),
            Instruction::Goto => self.program_idx += self.data[self.data_idx].0 as isize,
            Instruction::Next => {
                self.data_idx += 1;
                if self.data_idx >= self.data.len() {
                    self.data.push(BalancedSept(0));
                }
            }
            Instruction::Back => self.data_idx += 1,
        }

        self.God = self.God.next_cycle();
        self.program_idx += 1;

        // println!(
        //     "\n ip: {}, dp: {}, G: {}",
        //     self.program_idx, self.data_idx, self.God.0
        // );

        true
    }
}

#[derive(Debug, Clone, Copy)]
struct BalancedSept(i8);

impl BalancedSept {
    /// Provided by Ash on behalf of God
    pub fn next_cycle(&self) -> Self {
        let val = match self.0 {
            -3 => 2,
            -2 => 3,
            -1 => 0,
            0 => -2,
            1 => -3,
            2 => -1,
            3 => 1,
            _ => unreachable!(),
        };
        BalancedSept(val)
    }

    pub fn add(&self, other: &BalancedSept) -> BalancedSept {
        let val = self.0 + other.0;

        let normalised = ((val + 3) % 7) - 3;
        BalancedSept(normalised)
    }
}

enum Instruction {
    Pray,
    RecieveWisdom,
    Listen,
    Minister,
    Goto,
    Next,
    Back,
}

impl Instruction {
    pub fn parse(val: char) -> Option<Instruction> {
        match val.to_ascii_uppercase() {
            'P' => Some(Instruction::Pray),
            'R' => Some(Instruction::RecieveWisdom),
            'L' => Some(Instruction::Listen),
            'M' => Some(Instruction::Minister),
            'G' => Some(Instruction::Goto),
            'N' => Some(Instruction::Next),
            'B' => Some(Instruction::Back),
            _ => None,
        }
    }
}

// instructions:
// pray
// listen to god
// input
// output
// goto if zero
// move forward
// move backward

fn main() {
    let Some(filename) = env::args().into_iter().skip(1).next() else {
        println!("No prayer description recieved");
        return;
    };

    // println!("{filename}");

    let prayer = fs::read_to_string(filename).unwrap();
    let test = "rmrmrmrm";

    let mut state = Interpreter::new(&prayer.trim()).unwrap();

    while state.step() {}
    println!("");
}
