def blocks_for(byte_count):
    """Return the number of 4096-byte blocks needed for byte_count bytes."""
    return (byte_count + 4095) // 4096
