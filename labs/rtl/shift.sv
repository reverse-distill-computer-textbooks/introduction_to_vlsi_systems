module shift4 (
    input  logic clk,
    input  logic reset,
    input  logic serial_in,
    output logic [3:0] value
);
    always_ff @(posedge clk) begin
        if (reset) value <= 4'b0;
        else value <= {value[2:0], serial_in};
    end
endmodule

module shift_tb;
    logic clk = 0;
    logic reset = 1;
    logic serial_in = 0;
    logic [3:0] value;

    shift4 dut(.clk(clk), .reset(reset), .serial_in(serial_in), .value(value));

    task automatic tick(input logic bit_in, input logic [3:0] expected);
        serial_in = bit_in;
        #5 clk = 1;
        #1;
        if (value !== expected) $fatal(1, "expected %b, got %b", expected, value);
        #4 clk = 0;
    endtask

    initial begin
        tick(0, 4'b0000);
        reset = 0;
        tick(1, 4'b0001);
        tick(0, 4'b0010);
        tick(1, 4'b0101);
        tick(1, 4'b1011);
        tick(0, 4'b0110);
        $display("PASS: abstract shift agrees with expected state progression");
        $finish;
    end
endmodule
