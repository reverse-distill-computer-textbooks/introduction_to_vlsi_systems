# Independent companion labs

Run the models from the repository root with Python 3.10+ and Rust 1.74+. They use only each language's standard library. Each executable checks invariants before printing its output. An optional argument from `1` through `9` prints only that chapter's result.

```sh
python3 labs/vlsi.py
rustc --edition=2021 labs/vlsi.rs -o /tmp/vlsi-lab
/tmp/vlsi-lab
python3 labs/vlsi.py 5
/tmp/vlsi-lab 5
```

The nine checkpoints are RC midpoint delay, Poisson zero-defect yield, serial shifts, rectangle placement, carry versus signed overflow, controller sequencing, setup and C-element logic, a dot product, and a one-bit erasure limit. Their inputs and formulas are teaching examples. They do not correspond to foundry sign-off, transistor simulation, a multiproject chip submission, a real OM2 reconstruction, metastability measurement, or complete processor-array execution.

An optional SystemVerilog exercise models the rising-edge shift register from chapter 3; its testbench is included in the same source file:

```sh
iverilog -g2012 -s shift_tb -o /tmp/vlsi-shift labs/rtl/shift.sv
vvp /tmp/vlsi-shift
```

This RTL describes ideal sampled logic, not a two-phase dynamic circuit. Only the prose topics and order follow the 1980 book; all lab code, examples, and answers are independent.
