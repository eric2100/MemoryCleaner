from blocks import blocks_for

# Return the smallest number of complete 4096-byte blocks needed to hold
# a nonnegative byte count. There is no limit on the size of the integer.
for size, expected in [(0, 0), (1, 1), (4095, 1), (4096, 1), (4097, 2), (8192, 2), (2**62 + 1, 2**50 + 1)]:
    actual = blocks_for(size)
    assert type(actual) is int and actual == expected, f"blocks_for({size}): expected {expected}, got {actual}"
print("All 7 cases passed.")
