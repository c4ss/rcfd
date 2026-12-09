// A learner's first path: the example case it makes and the run action it starts (`first.run_example`, a run-control
// action of runs.ts that asks for the engine's start plan, so the run's fields are stored and the first result can be a
// picture). The example case is the engine's built-in template `lid_driven_cavity`, written by the engine's `new_case`.

/** The engine's built-in template the path makes its case from (`new_case {template}`). */
export const FIRST_TEMPLATE = 'lid_driven_cavity';
/** The name the path gives the case: `cases/first-cavity.toml`. */
const FIRST_CASE_NAME = 'first-cavity';
export const FIRST_CASE = `cases/${FIRST_CASE_NAME}.toml`;

export const FIRST_RUN_EXAMPLE = 'first.run_example';

/** The stored field the first picture shows (the engine's default store keeps ux, uy, uz and p). */
export const FIRST_FIELD = 'ux';
