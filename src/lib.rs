use js_sys::{Array, BigInt64Array};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub struct SATProblem {
    variables: Vec<u32>,
    logics: Vec<Vec<i64>>,
}
#[wasm_bindgen]
impl SATProblem {
    #[wasm_bindgen(constructor)]
    pub fn new(variables: Option<Vec<u32>>, logic: Option<Array<BigInt64Array>>) -> Self {
        SATProblem {
            variables: variables.unwrap_or_default(),
            logics: logic
                .map(|f| f.iter().map(|f| f.to_vec()).collect::<Vec<Vec<i64>>>())
                .unwrap_or_default(),
        }
    }
    #[wasm_bindgen]
    pub fn add_logic(&mut self, logic: BigInt64Array) {
        self.logics.push(logic.to_vec());
    }
    #[wasm_bindgen]
    pub fn add_logics(&mut self, logic: Array<BigInt64Array>) {
        self.logics
            .append(&mut logic.iter().map(|f| f.to_vec()).collect::<Vec<Vec<i64>>>());
    }
    #[wasm_bindgen]
    pub fn get_variables(&self) -> Vec<u32> {
        self.variables.clone()
    }
    #[wasm_bindgen]
    pub fn get_logics(&self) -> Vec<BigInt64Array> {
        self.logics
            .iter()
            .map(|f| BigInt64Array::new_from_slice(f))
            .collect::<Vec<BigInt64Array>>()
    }
}
