//! The case of the checks of F-1812 (ADR 1868): half of a bar between two floors, pulled in one state and free in the other, as
//! check D of ADR 1737 has it, with its keys of `[contact_solver]`.

/// The bar with `cells` along it; `keys` go into `[contact_solver]`, which has `state_path = "cycle"`.
pub fn bar(cells: usize, keys: &str) -> String {
    let (e, mu, press, length) = (2e11, 0.02, 1e-5, 110.0);
    let pull: f64 = mu * e * press * 100.0;
    let mut s = format!(
        "[bodies.bar]\nlengths = [{length:?}, 1.0, 1.0]\ndivisions = [{cells}, 1, 1]\n\n\
         [bodies.floor]\norigin = [-3.3, -1.0, -1.0]\nlengths = [117.0, 3.0, 1.0]\ndivisions = [4, 1, 1]\n\n\
         [materials.metal]\nelement_set = \"all\"\nyoungs_modulus = {e:?}\npoisson_ratio = 0.0\n\n"
    );
    let floor = ["floor.zmin", "floor.zmax"].into_iter();
    let floor = floor.flat_map(|set| ["x", "y", "z"].map(|k| (set, k)));
    let bar = [("bar.zmax", "z"), ("bar.ymin", "y"), ("bar.ymax", "y")];
    for (i, (set, k)) in bar.into_iter().chain(floor).enumerate() {
        s += &format!("[constraints.c{i}]\nset = \"{set}\"\ncomponents = [\"{k}\"]\n\n");
    }
    s + &format!(
        "[loads.pull]\nkind = \"traction\"\nset = \"bar.xmax\"\ntraction = [{pull:?}, 0.0, 0.0]\n\n\
         [contacts.floor]\nsurfaces = [\"bar.zmin\", \"floor.zmax\"]\nfriction = {mu:?}\ninterference = {press:?}\n\n\
         [contact_solver]\ntolerance = 1.0e-12\nsteps = 10\nstate_path = \"cycle\"\ncycle = [\"pulled\", \"rest\"]\n{keys}\n\n\
         [fatigue]\nfrequency = 1.0\nfatigue_strength = 9.0e8\nfatigue_exponent = -0.09\nultimate_strength = 1.2e9\n\n\
         [fatigue.states]\npulled = [\"pull\"]\nrest = []\n\n[output]\nvtu = \"r.vtu\"\nreport = \"r.json\"\n"
    )
}

/// The keys of a cycle that can not repeat within `passes`.
pub fn never(passes: usize) -> String {
    format!("max_passes = {passes}\nrepeat_tolerance = 1.0e-300")
}
