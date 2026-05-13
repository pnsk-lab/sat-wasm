import init, { DPLLSolver, SATProblem } from "./pkg/sat_wasm"

init().then(async () => {
    let sat = new SATProblem([1, 2])
    sat.addClause([1, -2])
    sat.addClause([1, -3])
    sat.addClause([1, -4])
    console.log("variables", sat.getVariables())
    console.log("logics", sat.getClauses())
    let solver = new DPLLSolver()
    console.log(solver.solve(sat))
})