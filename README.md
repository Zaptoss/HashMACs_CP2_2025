Build:
```bash
cargo build --release
```

Usage:
```bash
target/release/hashmacs_cp2_2025 --help
```

Visualization:
```bash
# Setup python venv
cd visualization
python3 -m venv venv
. venv/bin/activate
pip install -r requirements.txt

# Generate plots
python single_table.py
python many_tables.py
```
