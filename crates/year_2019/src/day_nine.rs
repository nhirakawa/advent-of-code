#![expect(clippy::unwrap_used, reason = "TODO(debt) - replace unwrap with ? or expect")]

use crate::computer::{self, Computer};

pub fn part_one(i: &str) -> anyhow::Result<impl ToString> {
    Ok(run_computer(i, 1))
}

pub fn part_two(i: &str) -> anyhow::Result<impl ToString> {
    Ok(run_computer(i, 2))
}

fn run_computer(i: &str, input: computer::Data) -> computer::Data {
    let mut computer = Computer::from_program(i);
    computer.push_input(input);
    computer.step_until_halt();
    let outputs = computer.get_outputs();
    for i in 0..outputs.len() - 1 {
        // TODO(debt) - return a Result and use ensure!
        assert_eq!(outputs[i], 0, "found abnormal output in {outputs:?}");
    }

    outputs.last().copied().unwrap()
}
