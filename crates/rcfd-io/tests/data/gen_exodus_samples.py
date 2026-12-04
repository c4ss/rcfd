"""Write the Exodus II samples of F-1036 (ADR 0951 D9) and their Gmsh MSH 2.2 ASCII twins.

The netCDF layout is written from the netCDF classic format specification (Unidata, "File Format Specifications", section
"The Format in Detail", "Note on vsize", "Notes on Computing File Offsets", "The 64-bit Offset Format"); the Exodus II names
from SAND92-2137 Appendix A (dimensions, connect#, elem_ss#, side_ss#, node_ns#, eb_prop1 with its "ID" name, coord), the
SEACAS large-model page (coordx, coordy, coordz) and the Nalu-Wind manual's eb_names and ss_names; the side numbering from
Table 4.2 of the SEACAS Exodus description. No netCDF or Exodus library is used: none is installed. Standard library only.

Run from anywhere: python gen_exodus_samples.py [output folder] (default: the folder of this script).
"""

import itertools
import struct
import sys
from pathlib import Path

NC_BYTE, NC_CHAR, NC_SHORT, NC_INT, NC_FLOAT, NC_DOUBLE = 1, 2, 3, 4, 5, 6
EXT = {NC_BYTE: 1, NC_CHAR: 1, NC_SHORT: 2, NC_INT: 4, NC_FLOAT: 4, NC_DOUBLE: 8}
CODE = {NC_BYTE: "b", NC_SHORT: "h", NC_INT: "i", NC_FLOAT: "f", NC_DOUBLE: "d"}
NC_DIMENSION, NC_VARIABLE, NC_ATTRIBUTE = 0x0A, 0x0B, 0x0C
HDF5_SIGNATURE = b"\x89HDF\r\n\x1a\n"

# Table 4.2 of the SEACAS Exodus description (first-order nodes, 1-based).
SIDES = {
    "tet": [(1, 2, 4), (2, 3, 4), (1, 4, 3), (1, 3, 2)],
    "hex": [(1, 2, 6, 5), (2, 3, 7, 6), (3, 4, 8, 7), (1, 5, 8, 4), (1, 4, 3, 2), (5, 6, 7, 8)],
}


def pad4(b, fill=b"\0"):
    return b + fill * ((4 - len(b) % 4) % 4)


def i32(v):
    return struct.pack(">i", v)


def nc_name(s):
    b = s.encode("utf-8")
    return i32(len(b)) + pad4(b)


def encode(t, values):
    if t == NC_CHAR:
        return bytes(values)
    return struct.pack(">%d%s" % (len(values), CODE[t]), *values)


def att_list(atts):
    if not atts:
        return i32(0) + i32(0)
    out = i32(NC_ATTRIBUTE) + i32(len(atts))
    for name, t, values in atts:
        if t == NC_CHAR:
            values = values.encode("utf-8") if isinstance(values, str) else values
        out += nc_name(name) + i32(t) + i32(len(values)) + pad4(encode(t, values))
    return out


def chars(rows, width):
    """A char array of `len(rows)` rows of `width` bytes, each name NUL-padded."""
    out = b""
    for r in rows:
        b = r.encode("utf-8")
        out += b + b"\0" * (width - len(b))
    return out


class Var:
    def __init__(self, name, dims, t, data, atts=()):
        self.name, self.dims, self.t, self.atts = name, list(dims), t, list(atts)
        self.data = data  # flat list of numbers, or bytes for NC_CHAR


def write_nc(path, version, dims, gatts, variables, numrecs=0):
    """Write a netCDF classic (version 1) or 64-bit offset (version 2) file."""
    dim_index = {n: i for i, (n, _) in enumerate(dims)}
    dim_len = dict(dims)
    rec = [v for v in variables if v.dims and dim_len[v.dims[0]] == 0]
    fixed = [v for v in variables if v not in rec]

    def vsize(v):
        n = EXT[v.t]
        for d in v.dims:
            if dim_len[d] != 0:
                n *= dim_len[d]
        return n + (4 - n % 4) % 4

    def header(begins):
        out = b"CDF" + bytes([version]) + i32(numrecs)
        out += i32(NC_DIMENSION) + i32(len(dims)) if dims else i32(0) + i32(0)
        for n, ln in dims:
            out += nc_name(n) + i32(ln)
        out += att_list(gatts)
        out += i32(NC_VARIABLE) + i32(len(variables)) if variables else i32(0) + i32(0)
        for v in variables:
            out += nc_name(v.name) + i32(len(v.dims))
            for d in v.dims:
                out += i32(dim_index[d])
            out += att_list(v.atts) + i32(v.t) + i32(vsize(v))
            out += struct.pack(">q" if version == 2 else ">i", begins[v.name])
        return out

    size = len(header({v.name: 0 for v in variables}))
    begins, at = {}, size
    for v in fixed:
        begins[v.name] = at
        at += vsize(v)
    recsize = sum(vsize(v) for v in rec)
    for v in rec:
        begins[v.name] = at
        at += vsize(v)
    out = header(begins)
    assert len(out) == size
    for v in fixed:
        b = encode(v.t, v.data)
        assert len(b) <= vsize(v), v.name
        out += b + b"\0" * (vsize(v) - len(b))
    for r in range(numrecs):
        for v in rec:
            per = vsize(v) // EXT[v.t] if v.t != NC_CHAR else vsize(v)
            n = 1
            for d in v.dims[1:]:
                n *= dim_len[d]
            b = encode(v.t, v.data[r * n:(r + 1) * n])
            out += b + b"\0" * (vsize(v) - len(b))
    assert recsize >= 0
    Path(path).write_bytes(out)


def write_exodus(path, version, points, blocks, side_sets, node_sets, names=(True, True, True), coord_form="xyz",
                 float_type=NC_DOUBLE, numrecs=0, num_dim=3):
    """blocks: (id, name, elem_type, connectivity rows, 1-based); side_sets: (id, name, [(element, side)]);
    node_sets: (id, name, [node])."""
    len_name = 33
    dims = [("len_string", 33), ("len_line", 81), ("four", 4), ("len_name", len_name), ("time_step", 0),
            ("num_dim", num_dim), ("num_nodes", len(points)), ("num_elem", sum(len(b[3]) for b in blocks)),
            ("num_el_blk", len(blocks))]
    if node_sets:
        dims.append(("num_node_sets", len(node_sets)))
    if side_sets:
        dims.append(("num_side_sets", len(side_sets)))
    for i, b in enumerate(blocks, 1):
        dims += [("num_el_in_blk%d" % i, len(b[3])), ("num_nod_per_el%d" % i, len(b[3][0]))]
    for k, s in enumerate(side_sets, 1):
        dims.append(("num_side_ss%d" % k, len(s[2])))
    for j, s in enumerate(node_sets, 1):
        dims.append(("num_nod_ns%d" % j, len(s[2])))
    word = 8 if float_type == NC_DOUBLE else 4
    gatts = [("api_version", NC_FLOAT, [5.22]), ("version", NC_FLOAT, [5.22]),
             ("floating_point_word_size", NC_INT, [word]), ("file_size", NC_INT, [1]),
             ("title", NC_CHAR, "rcfd F-1036 sample (ADR 0951)")]
    vs = [Var("time_whole", ["time_step"], float_type, [0.0] * numrecs)]
    vs.append(Var("eb_status", ["num_el_blk"], NC_INT, [1] * len(blocks)))
    vs.append(Var("eb_prop1", ["num_el_blk"], NC_INT, [b[0] for b in blocks], [("name", NC_CHAR, "ID")]))
    if names[0]:
        vs.append(Var("eb_names", ["num_el_blk", "len_name"], NC_CHAR, chars([b[1] for b in blocks], len_name)))
    if node_sets:
        vs.append(Var("ns_status", ["num_node_sets"], NC_INT, [1] * len(node_sets)))
        vs.append(Var("ns_prop1", ["num_node_sets"], NC_INT, [s[0] for s in node_sets], [("name", NC_CHAR, "ID")]))
        if names[2]:
            vs.append(Var("ns_names", ["num_node_sets", "len_name"], NC_CHAR,
                          chars([s[1] for s in node_sets], len_name)))
    if side_sets:
        vs.append(Var("ss_status", ["num_side_sets"], NC_INT, [1] * len(side_sets)))
        vs.append(Var("ss_prop1", ["num_side_sets"], NC_INT, [s[0] for s in side_sets], [("name", NC_CHAR, "ID")]))
        if names[1]:
            vs.append(Var("ss_names", ["num_side_sets", "len_name"], NC_CHAR,
                          chars([s[1] for s in side_sets], len_name)))
    axes = ["x", "y", "z"][:num_dim]
    if coord_form == "xyz":
        for a, ax in enumerate(axes):
            vs.append(Var("coord" + ax, ["num_nodes"], float_type, [p[a] for p in points]))
    else:
        flat = [p[a] for a in range(num_dim) for p in points]
        vs.append(Var("coord", ["num_dim", "num_nodes"], float_type, flat))
    vs.append(Var("coor_names", ["num_dim", "len_name"], NC_CHAR, chars([a.upper() for a in axes], len_name)))
    for i, b in enumerate(blocks, 1):
        flat = [n for row in b[3] for n in row]
        vs.append(Var("connect%d" % i, ["num_el_in_blk%d" % i, "num_nod_per_el%d" % i], NC_INT, flat,
                      [("elem_type", NC_CHAR, b[2])]))
    for k, s in enumerate(side_sets, 1):
        vs.append(Var("elem_ss%d" % k, ["num_side_ss%d" % k], NC_INT, [e for e, _ in s[2]]))
        vs.append(Var("side_ss%d" % k, ["num_side_ss%d" % k], NC_INT, [f for _, f in s[2]]))
    for j, s in enumerate(node_sets, 1):
        vs.append(Var("node_ns%d" % j, ["num_nod_ns%d" % j], NC_INT, list(s[2])))
    write_nc(path, version, dims, gatts, vs, numrecs)


def write_msh(path, points, cell_groups, surface_groups):
    """Gmsh MSH 2.2 ASCII: cell_groups (name, gmsh type, rows), surface_groups (name, rows); nodes 1-based."""
    names = [(3, n) for n, _, _ in cell_groups] + [(2, n) for n, _ in surface_groups]
    lines = ["$MeshFormat", "2.2 0 8", "$EndMeshFormat", "$PhysicalNames", str(len(names))]
    for tag, (dim, n) in enumerate(names, 1):
        lines.append('%d %d "%s"' % (dim, tag, n))
    lines += ["$EndPhysicalNames", "$Nodes", str(len(points))]
    for i, p in enumerate(points, 1):
        lines.append("%d %r %r %r" % (i, p[0], p[1], p[2]))
    lines.append("$EndNodes")
    elems = []
    tag = len(cell_groups)
    for g, (n, rows) in enumerate(surface_groups):
        for r in rows:
            elems.append((2 if len(r) == 3 else 3, tag + g + 1, r))
    for g, (n, t, rows) in enumerate(cell_groups):
        for r in rows:
            elems.append((t, g + 1, r))
    lines += ["$Elements", str(len(elems))]
    for i, (t, phys, r) in enumerate(elems, 1):
        lines.append("%d %d 2 %d %d %s" % (i, t, phys, phys, " ".join(str(x) for x in r)))
    lines.append("$EndElements")
    Path(path).write_bytes(("\n".join(lines) + "\n").encode("ascii"))


def side_nodes(kind, row, side):
    return tuple(row[i - 1] for i in SIDES[kind][side - 1])


def cantilever():
    """The cantilever of cantilever_hex8.toml at Hex8 20 x 2 x 2: L = 2 m, h = 0.1 m."""
    nx, ny, nz, length, h = 20, 2, 2, 2.0, 0.1

    def node(i, j, k):
        return 1 + i + (nx + 1) * (j + (ny + 1) * k)

    points = [(length * i / nx, h * j / ny, h * k / nz) for k in range(nz + 1) for j in range(ny + 1)
              for i in range(nx + 1)]
    rows, xmin, xmax = [], [], []
    for k in range(nz):
        for j in range(ny):
            for i in range(nx):
                rows.append((node(i, j, k), node(i + 1, j, k), node(i + 1, j + 1, k), node(i, j + 1, k),
                             node(i, j, k + 1), node(i + 1, j, k + 1), node(i + 1, j + 1, k + 1),
                             node(i, j + 1, k + 1)))
                e = len(rows)
                if i == 0:
                    xmin.append((e, 4))
                if i == nx - 1:
                    xmax.append((e, 2))
    blocks = [(1, "solid", "HEX8", rows)]
    side_sets = [(1, "xmin", xmin), (2, "xmax", xmax)]
    node_sets = [(1, "root_n0", [node(0, 0, 1)]), (2, "root_n1", [node(0, ny, 1)])]
    assert points[node(0, 0, 1) - 1] == (0.0, 0.0, 0.05) and points[node(0, ny, 1) - 1] == (0.0, 0.1, 0.05)
    return points, blocks, side_sets, node_sets


def tet_two_blocks():
    """[0, 2] x [0, 1] x [0, 1] as two unit cubes of six tetrahedra each (Kuhn split along the main diagonal)."""
    points = [(float(x), float(y), float(z)) for z in range(2) for y in range(2) for x in range(3)]

    def node(x, y, z):
        return 1 + x + 3 * (y + 2 * z)

    def vol(a, b, c, d):
        p = [points[n - 1] for n in (a, b, c, d)]
        u = [[p[i][k] - p[0][k] for k in range(3)] for i in (1, 2, 3)]
        return (u[0][0] * (u[1][1] * u[2][2] - u[1][2] * u[2][1]) - u[0][1] * (u[1][0] * u[2][2] - u[1][2] * u[2][0])
                + u[0][2] * (u[1][0] * u[2][1] - u[1][1] * u[2][0]))

    blocks = []
    for ox, (bid, name, etype) in enumerate([(10, "left", "TETRA"), (20, "right", "TET4")]):
        rows = []
        for perm in itertools.permutations(range(3)):
            v = [0, 0, 0]
            path = [tuple(v)]
            for ax in perm:
                v[ax] += 1
                path.append(tuple(v))
            t = [node(ox + a, b, c) for a, b, c in path]
            t = [t[0], t[1], t[2], t[3]] if vol(*t) > 0 else [t[0], t[2], t[1], t[3]]
            assert vol(*t) > 0
            rows.append(tuple(t))
        blocks.append((bid, name, etype, rows))
    all_rows = blocks[0][3] + blocks[1][3]

    def faces_at_x(x, rows, offset):
        out = []
        for e, r in enumerate(rows, 1 + offset):
            for s in range(1, 5):
                f = side_nodes("tet", r, s)
                if all(points[n - 1][0] == x for n in f):
                    out.append((e, s))
        return out

    side_sets = [(1, "xmin", faces_at_x(0.0, blocks[0][3], 0)), (2, "mid", faces_at_x(1.0, blocks[0][3], 0))]
    assert len(side_sets[0][2]) == 2 and len(side_sets[1][2]) == 2
    node_sets = [(10, "", [node(0, 0, 0)]), (20, "", [node(2, y, z) for z in range(2) for y in range(2)])]
    return points, blocks, side_sets, node_sets, all_rows


def main():
    out = Path(sys.argv[1]) if len(sys.argv) > 1 else Path(__file__).resolve().parent
    pts, blocks, ss, ns = cantilever()
    write_exodus(out / "exodus_cantilever_hex8.exo", 1, pts, blocks, ss, ns)
    write_exodus(out / "exodus_cantilever_hex8_64.e", 2, pts, blocks, ss, ns, numrecs=1)
    rows = blocks[0][3]
    surf = [(name, [side_nodes("hex", rows[e - 1], s) for e, s in sides]) for _, name, sides in ss]
    write_msh(out / "exodus_cantilever_hex8.msh", pts, [("solid", 5, rows)], surf)

    pts, blocks, ss, ns, all_rows = tet_two_blocks()
    write_exodus(out / "exodus_tet_two_blocks.exo", 1, pts, blocks, ss, ns, names=(True, True, False),
                 coord_form="coord", float_type=NC_FLOAT)
    surf = [(name, [side_nodes("tet", all_rows[e - 1], s) for e, s in sides]) for _, name, sides in ss]
    write_msh(out / "exodus_tet_two_blocks.msh", pts, [(b[1], 4, b[3]) for b in blocks], surf)

    # refusals (ADR 0951 R1): one element each
    wedge_pts = [(0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0), (1.0, 0.0, 1.0), (0.0, 1.0, 1.0)]
    write_exodus(out / "exodus_wedge6.exo", 1, wedge_pts, [(7, "w", "WEDGE6", [(1, 2, 3, 4, 5, 6)])], [], [])
    write_exodus(out / "exodus_shell4.exo", 1, wedge_pts[:4], [(8, "s", "SHELL4", [(1, 2, 3, 4)])], [], [])
    hex20_pts = [(float(i % 3), float((i // 3) % 3), float(i // 9)) for i in range(20)]
    write_exodus(out / "exodus_hex20.exo", 1, hex20_pts, [(9, "h", "HEX20", [tuple(range(1, 21))])], [], [])
    quad_pts = [(0.0, 0.0, 0.0), (1.0, 0.0, 0.0), (1.0, 1.0, 0.0), (0.0, 1.0, 0.0)]
    write_exodus(out / "exodus_2d.exo", 1, quad_pts, [(1, "q", "QUAD4", [(1, 2, 3, 4)])], [], [], num_dim=2)
    (out / "exodus_netcdf4_signature.exo").write_bytes(HDF5_SIGNATURE + b"\0" * 56)
    (out / "exodus_cdf5_signature.exo").write_bytes(b"CDF\x05" + b"\0" * 28)


if __name__ == "__main__":
    main()
