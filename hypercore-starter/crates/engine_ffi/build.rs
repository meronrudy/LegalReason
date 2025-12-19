fn main() {
    // Ensure macOS and other platforms link extension modules correctly
    // (e.g., -undefined dynamic_lookup on macOS)
    pyo3_build_config::add_extension_module_link_args();
}

