use crate::condition::Condition;
use crate::operation::Operation;
use crate::span::Span;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Instruction {
    operation: Operation,
    condition: Option<Condition>,
}

impl Instruction {
    pub fn new(operation: Operation, condition: Option<Condition>) -> Self {
        Self {
            operation,
            condition,
        }
    }

    pub fn parse(line: &str) -> Self {
        if let Some((op, cond)) = line.split_once(" if ") {
            Self::new(Operation::parse(op), Some(Condition::parse(cond)))
        } else {
            Self::new(Operation::parse(line), None)
        }
    }

    pub fn apply(self, acc: i64) -> i64 {
        if self.condition.is_none_or(|c| c.matches(acc)) {
            self.operation.apply(acc)
        } else {
            acc
        }
    }

    pub fn inputs_for(self, output: Span) -> impl Iterator<Item = Span> {
        let prev = self.operation.inverse().apply_span(output);

        let candidates = match self.condition {
            None => [Some(prev), None],
            Some(condition) => [condition.matching(prev), condition.non_matching(output)],
        };

        candidates.into_iter().flatten()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_unconditional() {
        assert_eq!(
            Instruction::parse("acc = 1538 - acc"),
            Instruction::new(Operation::Reflect(1538), None)
        );
    }

    #[test]
    fn parse_conditional_less_than() {
        assert_eq!(
            Instruction::parse("acc = acc + 48 if acc < 460"),
            Instruction::new(Operation::Add(48), Some(Condition::LessThan(460)))
        );
    }

    #[test]
    fn parse_conditional_greater_than() {
        assert_eq!(
            Instruction::parse("acc = 2109 - acc if acc > 1055"),
            Instruction::new(Operation::Reflect(2109), Some(Condition::GreaterThan(1055)))
        );
    }

    #[test]
    fn apply_unconditional() {
        let instruction = Instruction::new(Operation::Add(-3), None);
        assert_eq!(instruction.apply(11), 8);
    }

    #[test]
    fn apply_conditional_when_true() {
        let instruction = Instruction::new(Operation::Add(10), Some(Condition::LessThan(100)));
        assert_eq!(instruction.apply(90), 100);
    }

    #[test]
    fn apply_conditional_when_false() {
        let instruction = Instruction::new(Operation::Add(10), Some(Condition::LessThan(100)));
        assert_eq!(instruction.apply(100), 100);
        assert_eq!(instruction.apply(105), 105);
    }

    fn sorted_inputs(instruction: Instruction, output: Span) -> Vec<Span> {
        let mut inputs: Vec<_> = instruction.inputs_for(output).collect();
        inputs.sort_unstable_by_key(|span| span.start());
        inputs
    }

    #[test]
    fn inputs_for_unconditional() {
        let add = Instruction::new(Operation::Add(3), None);
        assert_eq!(
            sorted_inputs(add, Span::new(10, 15).unwrap()),
            vec![Span::new(7, 12).unwrap()]
        );

        let reflect = Instruction::new(Operation::Reflect(20), None);
        assert_eq!(
            sorted_inputs(reflect, Span::new(5, 8).unwrap()),
            vec![Span::new(13, 16).unwrap()]
        );
    }

    #[test]
    fn inputs_for_conditional_both_branches() {
        let instruction = Instruction::new(Operation::Reflect(15), Some(Condition::GreaterThan(8)));
        assert_eq!(
            sorted_inputs(instruction, Span::new(5, 7).unwrap()),
            vec![Span::new(5, 7).unwrap(), Span::new(9, 11).unwrap()]
        );
    }

    #[test]
    fn inputs_for_conditional_only_ran() {
        let instruction = Instruction::new(Operation::Add(3), Some(Condition::LessThan(10)));
        assert_eq!(
            sorted_inputs(instruction, Span::new(5, 8).unwrap()),
            vec![Span::new(2, 5).unwrap()]
        );
    }

    #[test]
    fn inputs_for_conditional_only_skipped() {
        let instruction = Instruction::new(Operation::Add(3), Some(Condition::LessThan(10)));
        assert_eq!(
            sorted_inputs(instruction, Span::new(15, 20).unwrap()),
            vec![Span::new(15, 20).unwrap()]
        );
    }

    #[test]
    fn inputs_for_conditional_impossible_output() {
        let instruction = Instruction::new(Operation::Add(-3), Some(Condition::LessThan(10)));
        assert_eq!(
            sorted_inputs(instruction, Span::new(7, 10).unwrap()),
            Vec::<Span>::new()
        );
    }
}
