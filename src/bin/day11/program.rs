use crate::instruction::Instruction;
use crate::span_set::SpanSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Program {
    instructions: Vec<Instruction>,
}

impl Program {
    pub fn parse(input: &str) -> Self {
        let instructions = input
            .lines()
            .filter(|line| !line.is_empty())
            .map(Instruction::parse)
            .collect();

        Self { instructions }
    }

    pub fn run(&self, start: i64) -> i64 {
        let mut acc = start;
        for &instruction in &self.instructions {
            acc = instruction.apply(acc);
        }
        acc
    }

    pub fn inputs_for(&self, output: i64) -> SpanSet {
        let mut current = SpanSet::single(output);

        for &instruction in self.instructions.iter().rev() {
            let mut next = Vec::new();
            for &span in current.spans() {
                next.extend(instruction.inputs_for(span));
            }
            current = SpanSet::from_spans(next);
        }

        current
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::condition::Condition;
    use crate::operation::Operation;

    #[test]
    fn parse_multiline_program() {
        let input = "\
acc = acc + 3 if acc < 10
acc = 20 - acc
acc = 15 - acc if acc > 8
";

        assert_eq!(
            Program::parse(input),
            Program {
                instructions: vec![
                    Instruction::new(Operation::Add(3), Some(Condition::LessThan(10))),
                    Instruction::new(Operation::Reflect(20), None),
                    Instruction::new(Operation::Reflect(15), Some(Condition::GreaterThan(8))),
                ],
            }
        );
    }

    #[test]
    fn run_applies_instructions_in_order() {
        let program = Program {
            instructions: vec![
                Instruction::new(Operation::Add(-3), None),
                Instruction::new(Operation::Reflect(93), None),
            ],
        };

        assert_eq!(program.run(11), 85);
    }

    #[test]
    fn run_mini_example() {
        let program = Program {
            instructions: vec![
                Instruction::new(Operation::Add(3), Some(Condition::LessThan(10))),
                Instruction::new(Operation::Reflect(20), None),
                Instruction::new(Operation::Reflect(15), Some(Condition::GreaterThan(8))),
            ],
        };

        assert_eq!(program.run(7), 5);
        assert_eq!(program.run(9), 8);
        assert_eq!(program.run(10), 5);
        assert_eq!(program.run(15), 5);
    }

    #[test]
    fn inputs_for_mini_example() {
        let program = Program {
            instructions: vec![
                Instruction::new(Operation::Add(3), Some(Condition::LessThan(10))),
                Instruction::new(Operation::Reflect(20), None),
                Instruction::new(Operation::Reflect(15), Some(Condition::GreaterThan(8))),
            ],
        };

        assert_eq!(
            program.inputs_for(5).values().collect::<Vec<_>>(),
            vec![7, 10, 15]
        );

        assert_eq!(
            program.inputs_for(8).values().collect::<Vec<_>>(),
            vec![9, 12]
        );
    }
}
