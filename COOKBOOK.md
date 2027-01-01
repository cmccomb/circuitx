# circuitx cookbook

Run the recipe from a checkout of this crate. The Rust source shows the
inputs, calculation, and numerical checks.

## Loaded voltage divider

### Problem

Find the output voltage and delivered power of a loaded DC divider.

### Run

```sh
cargo run --locked --example voltage_divider
```

[Runnable Rust source](examples/voltage_divider.rs)

### Inputs and units

A 12 V source drives a 1 kΩ series resistor followed by a 2 kΩ resistor
to ground. A second 2 kΩ resistor loads the output in parallel.

### Expected results

The output is 6 V, the load absorbs 18 mW, and the source delivers
72 mW. The example checks the voltage, load power, and total power.

### How it works

The two lower resistors have a 1 kΩ equivalent resistance. That
matches the series resistance, so the output is half the supply
voltage. Branch power is positive when absorbed.

### Combine with EngX

Pass resistor power to [thermalx](https://github.com/cmccomb/thermalx) as a heat
input in the [resistive flow heater](https://github.com/cmccomb/engx/blob/main/examples/resistive_flow_heater.md).
