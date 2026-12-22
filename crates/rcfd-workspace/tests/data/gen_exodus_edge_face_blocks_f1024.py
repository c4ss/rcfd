"""Write the Exodus II sample of ADR 1339 (F-1024): the mesh of exodus_tet_two_blocks.exo with 3 edge-block and 2 face-block elements.

The netCDF writer and the mesh are those of crates/rcfd-io/tests/data/gen_exodus_samples.py. The names of the edge and face blocks
(num_ed_blk, num_ed_in_blk#, num_nod_per_ed#, ed_prop1, ebconn#, and num_fa_blk, num_fa_in_blk#, num_nod_per_fa#, fa_prop1, fbconn#)
are those of the public SEACAS header exodusII_int.h. Standard library only.

Run from anywhere: python gen_exodus_edge_face_blocks_f1024.py [output folder] (default: the folder of this script).
"""

import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[2] / "rcfd-io" / "tests" / "data"))
sys.dont_write_bytecode = True
import gen_exodus_samples as g  # noqa: E402


def with_blocks(path, version, dims, gatts, variables, numrecs=0):
    ident = [("name", g.NC_CHAR, "ID")]
    dims = dims + [("num_edge", 3), ("num_ed_blk", 2), ("num_ed_in_blk1", 2), ("num_nod_per_ed1", 2), ("num_ed_in_blk2", 1),
                   ("num_nod_per_ed2", 2), ("num_face", 2), ("num_fa_blk", 1), ("num_fa_in_blk1", 2), ("num_nod_per_fa1", 3)]
    variables = variables + [
        g.Var("ed_prop1", ["num_ed_blk"], g.NC_INT, [100, 101], ident),
        g.Var("ebconn1", ["num_ed_in_blk1", "num_nod_per_ed1"], g.NC_INT, [1, 2, 2, 3], [("elem_type", g.NC_CHAR, "EDGE2")]),
        g.Var("ebconn2", ["num_ed_in_blk2", "num_nod_per_ed2"], g.NC_INT, [4, 5], [("elem_type", g.NC_CHAR, "EDGE2")]),
        g.Var("fa_prop1", ["num_fa_blk"], g.NC_INT, [200], ident),
        g.Var("fbconn1", ["num_fa_in_blk1", "num_nod_per_fa1"], g.NC_INT, [1, 2, 5, 2, 3, 6], [("elem_type", g.NC_CHAR, "TRI3")]),
    ]
    WRITE(path, version, dims, gatts, variables, numrecs)


WRITE = g.write_nc

if __name__ == "__main__":
    out = Path(sys.argv[1]) if len(sys.argv) > 1 else HERE
    pts, blocks, ss, ns, _ = g.tet_two_blocks()
    args = dict(names=(True, True, False), coord_form="coord", float_type=g.NC_FLOAT)
    g.write_nc = with_blocks
    g.write_exodus(out / "exodus_edge_face_blocks_f1024.exo", 1, pts, blocks, ss, ns, **args)
