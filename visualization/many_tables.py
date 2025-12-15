
import numpy as np
import plotly.graph_objects as go

def hellman_success_probability(n: float, m: int, t: int) -> float:
    t_f = float(t)
    m_use = min(m, int(np.floor((n - 1.0) / t_f)))
    if m_use <= 0:
        return 0.0

    i = np.arange(1, m_use + 1, dtype=np.float64)
    x = (i * t_f) / n  # 0 < x < 1
    l = (t_f + 1.0) * np.log1p(-x)      # (t+1)*ln(1-x)
    one_minus_pow = -np.expm1(l)        # 1 - (1-x)^(t+1)
    numer = one_minus_pow - x           # (1-x) - (1-x)^(t+1)
    return float(np.sum(numer / (i * t_f)))

# ----------------- CONFIG -----------------
N = 2**32

m_pows = np.arange(4, 15)   # m = 2^4 .. 2^14
t_pows = np.arange(4, 15)    # t = 2^4  .. 2^14

m_vals = (2 ** m_pows).astype(int)
t_vals = (2 ** t_pows).astype(int)

# ----------------- COMPUTE GRID -----------------
M, T = np.meshgrid(m_vals, t_vals, indexing="xy")
P = np.zeros_like(M, dtype=np.float64)

for r in range(T.shape[0]):
    for c in range(T.shape[1]):
        P[r, c] = 1 - (1 - hellman_success_probability(N, int(M[r, c]), int(T[r, c]))) ** int(M[r, c])

X = np.log2(M).astype(float)
Y = np.log2(T).astype(float)
Z = P

# ----------------- PLOTLY SURFACE -----------------
fig = go.Figure(
    data=[
        go.Surface(
            x=X, y=Y, z=Z,
            colorbar=dict(title="p_succ")
        )
    ]
)

fig.update_layout(
    title="Hellman (many tables) success probability surface (N=2^32)",
    scene=dict(
        xaxis_title="log2(m)",
        yaxis_title="log2(t)",
        zaxis_title="p_succ (estimate)"
    ),
    margin=dict(l=0, r=0, t=50, b=0)
)

out_path = "many_tables.html"
fig.write_html(out_path, include_plotlyjs="cdn")
print(f"Saved interactive plot to: {out_path}")
