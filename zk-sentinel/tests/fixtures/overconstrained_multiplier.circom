pragma circom 2.0.0;

template Multiplier() {
    signal input a;
    signal input b;
    signal output c;

    c <== a * b;
    // VULNERABILITY: Over-constrained, forces a == b
    a === b;
}

component main = Multiplier();
