//! @implements FR-001 BR-001 BR-002 BR-003 BR-004
#![forbid(unsafe_code)]

use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Pending,
    Running,
    Done,
}

pub struct Task {
    pub id: String,
    pub skill: String,
    pub state: State,
    pub after: Vec<String>,
}

pub struct Agent {
    pub id: String,
    pub skills: Vec<String>,
    pub available: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Decision<'a> {
    Assign { task: &'a str, agent: &'a str },
    NoMatchingAgent,
    WorkInProgress,
    Complete,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Refusal {
    InvalidSnapshot,
    InvalidDependency,
}

fn valid_name(name: &str) -> bool {
    (1..=48).contains(&name.len())
        && name
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
}

fn unique<'a>(mut names: impl Iterator<Item = &'a String>) -> bool {
    let mut seen = BTreeSet::new();
    names.all(|name| seen.insert(name))
}

fn validate(tasks: &[Task], agents: &[Agent]) -> Result<(), Refusal> {
    if !(1..=64).contains(&tasks.len())
        || agents.len() > 64
        || !unique(tasks.iter().map(|t| &t.id))
        || !unique(agents.iter().map(|a| &a.id))
        || tasks
            .iter()
            .any(|t| !valid_name(&t.id) || !valid_name(&t.skill))
        || agents.iter().any(|a| {
            !valid_name(&a.id)
                || !(1..=16).contains(&a.skills.len())
                || !a.skills.iter().all(|s| valid_name(s))
                || !unique(a.skills.iter())
        })
    {
        return Err(Refusal::InvalidSnapshot);
    }

    // Verify the entire history before choosing even the first task.
    for (index, task) in tasks.iter().enumerate() {
        if task.after.len() > index
            || !unique(task.after.iter())
            || task.after.iter().any(|id| {
                !tasks[..index].iter().any(|prior| {
                    prior.id == *id && (task.state == State::Pending || prior.state == State::Done)
                })
            })
        {
            return Err(Refusal::InvalidDependency);
        }
    }
    Ok(())
}

pub fn decide<'a>(tasks: &'a [Task], agents: &'a [Agent]) -> Result<Decision<'a>, Refusal> {
    validate(tasks, agents)?;
    let mut fallback = Decision::Complete;
    let mut done = BTreeSet::new();
    for task in tasks {
        if task.state == State::Done {
            done.insert(&task.id);
        } else if task.state == State::Pending && task.after.iter().all(|id| done.contains(id)) {
            if let Some(agent) = agents
                .iter()
                .find(|a| a.available && a.skills.contains(&task.skill))
            {
                return Ok(Decision::Assign {
                    task: &task.id,
                    agent: &agent.id,
                });
            }
            fallback = Decision::NoMatchingAgent;
        } else if fallback == Decision::Complete {
            fallback = Decision::WorkInProgress;
        }
    }
    Ok(fallback)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn task(i: usize) -> Task {
        Task {
            id: format!("t{i}"),
            skill: "s0".into(),
            state: State::Pending,
            after: vec![],
        }
    }

    fn agent(i: usize) -> Agent {
        Agent {
            id: format!("a{i}"),
            skills: (0..16).map(|n| format!("s{n}")).collect(),
            available: true,
        }
    }

    #[test]
    fn snapshot_limits_are_inclusive() {
        let mut tasks: Vec<_> = (0..64).map(task).collect();
        let mut agents: Vec<_> = (0..64).map(agent).collect();
        tasks[63].id = "x".repeat(48);
        tasks[63].after = tasks[..63].iter().map(|t| t.id.clone()).collect();
        assert!(decide(&tasks, &agents).is_ok());
        tasks[63].id.push('x');
        assert_eq!(decide(&tasks, &agents), Err(Refusal::InvalidSnapshot));
        tasks[63].id.pop();
        tasks.push(task(64));
        assert_eq!(decide(&tasks, &agents), Err(Refusal::InvalidSnapshot));
        tasks.pop();
        agents.push(agent(64));
        assert_eq!(decide(&tasks, &agents), Err(Refusal::InvalidSnapshot));
        agents.pop();
        agents[63].skills.push("extra".into());
        assert_eq!(decide(&tasks, &agents), Err(Refusal::InvalidSnapshot));
        agents[63].skills.clear();
        assert_eq!(decide(&tasks, &agents), Err(Refusal::InvalidSnapshot));
    }

    #[test]
    fn all_three_by_three_skill_matrices_respect_both_priorities() {
        let mut tasks: Vec<_> = (0..3).map(task).collect();
        let mut agents: Vec<_> = (0..3).map(agent).collect();
        for (i, task) in tasks.iter_mut().enumerate() {
            task.skill = format!("s{i}");
        }
        // Row-major bits encode task x agent compatibility. The lowest enabled bit wins.
        for skills in 0..512_u32 {
            for available in 0..8_u32 {
                for (i, agent) in agents.iter_mut().enumerate() {
                    agent.available = available & (1 << i) != 0;
                    agent.skills = vec!["other".into()];
                    for (j, task) in tasks.iter().enumerate() {
                        if skills & (1 << (j * 3 + i)) != 0 {
                            agent.skills.push(task.skill.clone());
                        }
                    }
                }
                let eligible = skills & (available * 0b001_001_001);
                let bit = eligible.trailing_zeros() as usize;
                let expected = if eligible == 0 {
                    Decision::NoMatchingAgent
                } else {
                    Decision::Assign {
                        task: &tasks[bit / 3].id,
                        agent: &agents[bit % 3].id,
                    }
                };
                assert_eq!(decide(&tasks, &agents), Ok(expected));
            }
        }
    }
}
