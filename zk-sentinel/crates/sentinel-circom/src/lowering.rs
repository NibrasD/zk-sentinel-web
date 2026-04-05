use crate::ast::*;
use sentinel_core::{circuit::LinearCombination, circuit::SignalId, Constraint, FieldElement, Result, SentinelError, Signal, SignalKind as CoreSignalKind, ZkCircuit};
use std::collections::HashMap;

pub fn lower_to_circuit(ast: CircomFile) -> Result<ZkCircuit> {
    let main_comp = ast.main_component.ok_or_else(|| SentinelError::ParseError("No main component found".to_string()))?;
    let template = ast.templates.iter().find(|t| t.name == main_comp.template_name)
        .ok_or_else(|| SentinelError::ParseError(format!("Template {} not found", main_comp.template_name)))?;

    let mut signals = HashMap::new();
    let mut constraints = Vec::new();
    let mut public_inputs = Vec::new();
    let mut signal_name_to_id = HashMap::new();
    let mut next_id = 1;

    // Add ONE signal
    let one_id = 0;
    signals.insert(one_id, Signal {
        name: "ONE".to_string(),
        kind: CoreSignalKind::Intermediate,
    });
    signal_name_to_id.insert("ONE".to_string(), one_id);

    for sig in &template.signals {
        let kind = match sig.kind {
            SignalKind::Input => CoreSignalKind::Input,
            SignalKind::Output => CoreSignalKind::Output,
            SignalKind::Intermediate => CoreSignalKind::Intermediate,
        };
        let id = next_id;
        next_id += 1;
        signals.insert(id, Signal {
            name: sig.name.clone(),
            kind,
        });
        signal_name_to_id.insert(sig.name.clone(), id);
        
        if kind == CoreSignalKind::Input {
            // For simplicity, all inputs are public in this IR
            public_inputs.push(id);
        }
    }

    let mut assignments = Vec::new();
    let mut asserts = Vec::new();

    for stmt in &template.statements {
        match stmt {
            Statement::Constraint(c) => {
                let left = lower_expr(&c.left, &signal_name_to_id)?;
                let right = lower_expr(&c.right, &signal_name_to_id)?;
                constraints.push(Constraint {
                    a: left,
                    b: right,
                    c: LinearCombination::new(), // Simplified: A = B -> A - B = 0
                });
            }
            Statement::AssignConstraint(c) => {
                let left = lower_expr(&c.left, &signal_name_to_id)?;
                let right = lower_expr(&c.right, &signal_name_to_id)?;
                let constraint = Constraint {
                    a: left.clone(),
                    b: right.clone(),
                    c: LinearCombination::new(),
                };
                constraints.push(constraint.clone());
                assignments.push(constraint);
            }
            Statement::Assign(c) => {
                let left = lower_expr(&c.left, &signal_name_to_id)?;
                let right = lower_expr(&c.right, &signal_name_to_id)?;
                assignments.push(Constraint {
                    a: left,
                    b: right,
                    c: LinearCombination::new(),
                });
            }
            Statement::Assert(c) => {
                let cond = lower_expr(&c.condition, &signal_name_to_id)?;
                asserts.push(Constraint {
                    a: cond,
                    b: LinearCombination::new(),
                    c: LinearCombination::new(),
                });
            }
        }
    }

    Ok(ZkCircuit {
        signals,
        constraints,
        assignments,
        asserts,
        public_inputs,
    })
}

fn lower_expr(expr: &Expression, name_to_id: &HashMap<String, SignalId>) -> Result<LinearCombination> {
    let mut lc = LinearCombination::new();
    match expr {
        Expression::Identifier(name, _) => {
            let id = name_to_id.get(name).ok_or_else(|| SentinelError::ParseError(format!("Unknown signal {}", name)))?;
            lc.insert(*id, FieldElement::from(1u64));
        }
        Expression::Literal(val, _) => {
            let num = val.parse::<u64>().map_err(|_| SentinelError::ParseError(format!("Invalid number {}", val)))?;
            lc.insert(0, FieldElement::from(num)); // 0 is ONE signal
        }
        Expression::BinOp(left, op, right, _) => {
            let left_lc = lower_expr(left, name_to_id)?;
            let right_lc = lower_expr(right, name_to_id)?;
            
            // Simplified: just merge them for now, assuming simple linear combinations
            for (id, val) in left_lc {
                *lc.entry(id).or_insert(FieldElement::from(0u64)) = val;
            }
            for (id, val) in right_lc {
                let current = lc.entry(id).or_insert(FieldElement::from(0u64));
                match op {
                    BinOp::Add => *current = *current + val,
                    BinOp::Sub => *current = *current - val,
                    _ => {} // Simplified
                }
            }
        }
        _ => {}
    }
    Ok(lc)
}
