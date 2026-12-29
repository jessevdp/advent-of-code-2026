use crate::condition::Condition;
use crate::operation::Operation;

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
}
