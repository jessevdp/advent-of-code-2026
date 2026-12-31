use crate::condition::Condition;
use crate::operation::Operation;
use crate::span_set::SpanSet;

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

    pub fn inputs_for(self, output: SpanSet) -> SpanSet {
        let inverse = self.operation.inverse();
        match self.condition {
            None => output.apply(inverse),
            Some(condition) => {
                let skipped = output.non_matching(condition);
                let ran = output.apply(inverse).matching(condition);
                ran.merge(&skipped)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::span::Span;

    fn span(start: i64, end: i64) -> Span {
        Span::new(start, end).unwrap()
    }

    fn set(spans: Vec<Span>) -> SpanSet {
        SpanSet::from_sorted(spans)
    }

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

    #[test]
    fn inputs_for_unconditional() {
        let add = Instruction::new(Operation::Add(3), None);
        assert_eq!(
            add.inputs_for(set(vec![span(10, 15), span(20, 22)]))
                .spans(),
            &[span(7, 12), span(17, 19)]
        );

        let reflect = Instruction::new(Operation::Reflect(20), None);
        assert_eq!(
            reflect
                .inputs_for(set(vec![span(5, 8), span(10, 12)]))
                .spans(),
            &[span(9, 11), span(13, 16)]
        );
    }

    #[test]
    fn inputs_for_conditional_both_branches() {
        let instruction = Instruction::new(Operation::Reflect(15), Some(Condition::GreaterThan(8)));
        assert_eq!(
            instruction.inputs_for(set(vec![span(5, 7)])).spans(),
            &[span(5, 7), span(9, 11)]
        );
    }

    #[test]
    fn inputs_for_conditional_only_ran() {
        let instruction = Instruction::new(Operation::Add(3), Some(Condition::LessThan(10)));
        assert_eq!(
            instruction.inputs_for(set(vec![span(5, 8)])).spans(),
            &[span(2, 5)]
        );
    }

    #[test]
    fn inputs_for_conditional_only_skipped() {
        let instruction = Instruction::new(Operation::Add(3), Some(Condition::LessThan(10)));
        assert_eq!(
            instruction.inputs_for(set(vec![span(15, 20)])).spans(),
            &[span(15, 20)]
        );
    }

    #[test]
    fn inputs_for_conditional_impossible_output() {
        let instruction = Instruction::new(Operation::Add(-3), Some(Condition::LessThan(10)));
        assert_eq!(instruction.inputs_for(set(vec![span(7, 10)])).spans(), &[]);
    }

    #[test]
    fn inputs_for_conditional_stitches_branches() {
        let instruction = Instruction::new(Operation::Add(3), Some(Condition::LessThan(10)));
        let input = set(vec![span(1, 4), span(6, 13), span(15, 19)]);
        assert_eq!(
            instruction.inputs_for(input).spans(),
            &[span(-2, 1), span(3, 13), span(15, 19)]
        );
    }
}
