use circuitx::{Circuit, CircuitError};

fn main() -> Result<(), CircuitError> {
    let mut circuit = Circuit::new();
    let ground = circuit.ground();
    let supply = circuit.add_node();
    let output = circuit.add_node();

    let source = circuit.add_voltage_source(supply, ground, 12.0)?;
    let upper = circuit.add_resistor(supply, output, 1_000.0)?;
    let lower = circuit.add_resistor(output, ground, 2_000.0)?;
    let load = circuit.add_resistor(output, ground, 2_000.0)?;
    circuit.evaluate()?;

    let voltage = circuit.node_voltage(output).unwrap();
    let load_power = circuit.branch_result(load).unwrap().power;
    let source_power = circuit.branch_result(source).unwrap().power;
    let upper_power = circuit.branch_result(upper).unwrap().power;
    let lower_power = circuit.branch_result(lower).unwrap().power;
    assert!((voltage - 6.0).abs() < 1e-12);
    assert!((load_power - 0.018).abs() < 1e-12);
    assert!((source_power + upper_power + lower_power + load_power).abs() < 1e-12);
    println!(
        "Output {voltage:.1} V, load {:.0} mW, supply {:.0} mW",
        1_000.0 * load_power,
        -1_000.0 * source_power,
    );
    Ok(())
}
