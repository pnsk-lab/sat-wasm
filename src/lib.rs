use std::collections::HashMap;

use js_sys::{Array, Number};
use wasm_bindgen::{JsValue, prelude::*};

fn f64_to_clause_var(from: f64) -> Result<i64, &'static str> {
    if from.trunc() != from || from == 0.0 {
        Err("number have to be integer and non-0")
    } else if -((2i64.pow(53) - 1i64) as f64) <= from && from <= (2i64.pow(53) - 1i64) as f64 {
        Ok(from as i64)
    } else {
        Err("number have to be in safe value")
    }
}
fn f64_to_variable(from: f64) -> Result<u64, &'static str> {
    if from.trunc() != from || from == 0.0 {
        Err("number have to be integer and non-0")
    } else if 1.0 <= from && from <= (2u64.pow(53) - 1u64) as f64 {
        Ok(from as u64)
    } else {
        Err("number have to be in safe value")
    }
}

fn js_value_to_clause_var(from: JsValue) -> i64 {
    f64_to_clause_var(from.as_f64().expect("clause literals must be numbers"))
        .expect("clause literals must be non-zero safe integers")
}

fn array_to_clause(from: Array) -> Vec<i64> {
    from.iter().map(js_value_to_clause_var).collect()
}

fn js_value_to_variable(from: JsValue) -> u64 {
    f64_to_variable(from.as_f64().expect("variables must be numbers"))
        .expect("variables must be non-zero safe integers")
}

fn array_to_variables(from: Array) -> Vec<u64> {
    from.iter().map(js_value_to_variable).collect()
}

fn number_array_to_variables(from: NumberArray) -> Vec<u64> {
    array_to_variables(from.unchecked_into())
}

fn number_array_to_clause(from: NumberArray) -> Vec<i64> {
    array_to_clause(from.unchecked_into())
}

fn number_matrix_to_clauses(from: NumberMatrix) -> Vec<Vec<i64>> {
    let outer: Array = from.unchecked_into();
    outer
        .iter()
        .map(|clause| array_to_clause(clause.unchecked_into()))
        .collect()
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(typescript_type = "number[]")]
    pub type NumberArray;

    #[wasm_bindgen(typescript_type = "number[][]")]
    pub type NumberMatrix;

    #[wasm_bindgen(typescript_type = "Record<string, boolean>")]
    pub type BoolMap;
}

#[wasm_bindgen]
pub struct SATProblem {
    variables: Vec<u64>,
    clauses: Vec<Vec<i64>>,
}
#[wasm_bindgen]
impl SATProblem {
    #[wasm_bindgen(constructor)]
    pub fn new(variables: Option<NumberArray>, clauses: Option<NumberMatrix>) -> Self {
        SATProblem {
            variables: variables.map(number_array_to_variables).unwrap_or_default(),
            clauses: clauses.map(number_matrix_to_clauses).unwrap_or_default(),
        }
    }
    #[wasm_bindgen]
    #[allow(nonstandard_style)]
    pub fn addClause(&mut self, clause: NumberArray) {
        self.clauses.push(number_array_to_clause(clause));
    }
    #[wasm_bindgen]
    #[allow(nonstandard_style)]
    pub fn addClauses(&mut self, clauses: NumberMatrix) {
        self.clauses.append(&mut number_matrix_to_clauses(clauses));
    }
    #[wasm_bindgen]
    #[allow(nonstandard_style)]
    pub fn getVariables(&self) -> NumberArray {
        let inner: Array<Number> = Array::new_typed();
        for variable in &self.variables {
            inner.push(&Number::from(*variable as f64));
        }
        inner.unchecked_into()
    }
    #[wasm_bindgen]
    #[allow(nonstandard_style)]
    pub fn getClauses(&self) -> NumberMatrix {
        let outer = Array::<Array<Number>>::new_typed();
        for clause in &self.clauses {
            let inner: Array<Number> = Array::new_typed();
            for lit in clause {
                inner.push(&Number::from(*lit as f64));
            }
            outer.push(inner.as_ref());
        }
        outer.unchecked_into()
    }
}

#[wasm_bindgen]
pub struct DPLLSolver {}
#[wasm_bindgen]
impl DPLLSolver {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self {}
    }
    fn solve_problem_reccursive(_problem: &SATProblem) -> Option<HashMap<u64, bool>> {
        None
    }
    #[wasm_bindgen]
    pub fn solve(&self, problem: &SATProblem) -> Option<BoolMap> {
        Self::solve_problem_reccursive(problem)
            .map(|f| serde_wasm_bindgen::to_value(&f).unwrap().unchecked_into())
    }
}
