pragma circom 2.0.0;

template Transfer() {
    signal input sender_balance;
    signal input amount;
    signal output new_balance;

    // VULNERABILITY: Missing constraint that new_balance == sender_balance - amount
    new_balance <-- sender_balance - amount;
}

component main = Transfer();
