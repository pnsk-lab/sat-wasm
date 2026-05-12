import init, { SATProblem } from "./pkg/sat_wasm"

init().then(async () => {
    let sat = new SATProblem(new Uint32Array([1, 2, 3, 4]))
    sat.add_logic(new BigInt64Array([1n, -2n]))
    sat.add_logic(new BigInt64Array([1n, -3n]))
    sat.add_logic(new BigInt64Array([1n, -4n]))
    console.log("variables", sat.get_variables())
    console.log("logics", sat.get_logics())
})