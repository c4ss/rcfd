#!/usr/bin/env python3
"""Write docs/roadmap-progress.svg and docs/roadmap-categories.svg from docs/roadmap.json.

The category of each item is listed in CATEGORIES below (roadmap.json has only phases).
An item that is in no category is an error (exit status 1): add new ids here.

    python scripts/roadmap_progress.py           write both files
    python scripts/roadmap_progress.py --check   write nothing; exit status 1 if either file differs from what would be written
"""
import json
import pathlib
import sys
from collections import Counter

CHECK = "--check" in sys.argv[1:]
if [a for a in sys.argv[1:] if a != "--check"]:
    sys.exit("usage: roadmap_progress.py [--check]")
root = pathlib.Path(__file__).resolve().parent.parent
data = json.loads((root / "docs/roadmap.json").read_text(encoding="utf-8"))
items = data["items"] if isinstance(data, dict) and "items" in data else data
status = {int(i["id"][2:]): i["status"] for i in items}

# (family, name, ids)
CATEGORIES = [
    ('Solver', 'Numerics and solvers', [3, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 105, 106, 107, 135, 201, 202, 204, 205, 208, 209, 210, 211, 246, 248, 256, 285, 291, 299, 301, 309, 321, 322, 344, 366, 367, 442, 443, 454, 467, 471, 474, 530, 531, 535, 536, 538, 550, 692, 738, 1130, 1192, 1131, 1312, 1314, 1315, 1316, 1317, 1324, 1326, 1330, 1331, 1332, 1333, 1338, 1335, 1339, 1344, 1345, 1346, 1350, 1351, 1352, 1356, 1374, 1376, 1379, 1394, 1419, 1427, 1428, 1431, 1436, 1438, 1439, 1443, 1441, 1444, 1445, 1446, 1454, 1455, 1451, 1473, 1477, 1482, 1547, 1511, 1570, 1586, 1587, 1588, 1589, 1485, 1487, 1489, 1491, 1492, 1499, 1543, 1545, 1549, 1551, 1590, 1598, 1602, 1605, 1607, 1610, 1612, 1617, 1618, 1620, 1622, 1623, 1624, 1625, 1630, 1631, 1634, 1636, 1644, 1646, 1647, 1648, 1649, 1701, 1702, 1703, 1704, 1705, 1706, 1707, 1717, 1718, 1719, 1697]),
    ('Solver', 'Turbulence', [40, 41, 42, 43, 44, 45, 46, 203, 206, 207, 286, 294, 295, 296, 300, 302, 1217, 1218, 1221, 1225, 1280, 1340, 1349, 1384, 1396, 1395, 1410, 1420, 1434, 1475, 1503, 1574, 1585, 1486, 1488, 1490, 1498, 1621, 1627, 1629]),
    ('Solver', 'Heat, materials and chemistry', [50, 51, 52, 53, 54, 110, 111, 112, 113, 129, 130, 212, 213, 214, 215, 216, 217, 220, 222, 223, 224, 225, 289, 298, 311, 1514, 1515, 1555, 1556, 1557, 1558, 1559, 1564, 1565, 1566, 1591, 1604, 1611, 1682, 1683, 1684, 1700, 1691, 1695, 1696, 1729, 1730]),
    ('Solver', 'Compressible flow and acoustics', [60, 61, 62, 136, 200, 221, 243, 316, 317, 318, 319, 320, 330, 331, 332, 333, 340, 341, 407, 446, 451, 452, 453, 473, 478, 480, 1354, 1368, 1373, 1378, 1693]),
    ('Solver', 'Multiphase and particles', [55, 56, 127, 128, 226, 227, 228, 245, 252, 253, 254, 255, 284, 292, 323, 326, 1222, 1226, 1227, 1228, 1234, 1386, 1387, 1392, 1393, 1400, 1414, 1416, 1417, 1425, 1426, 1474, 1560, 1561, 1562, 1563]),
    ('Solver', 'Moving meshes, rotors and coupling', [63, 114, 126, 134, 138, 139, 218, 219, 229, 230, 237, 242, 244, 247, 250, 251, 257, 258, 259, 290, 303, 304, 305, 308, 312, 313, 314, 334, 335, 336, 337, 338, 345, 346, 347, 349, 350, 351, 352, 353, 354, 355, 356, 357, 358, 359, 360, 361, 362, 363, 364, 365, 368, 369, 437, 440, 444, 445, 450, 466, 468, 472, 479, 481, 482, 483, 487, 494, 501, 503, 515, 517, 704, 707, 710, 711, 712, 720, 721, 724, 725, 729, 730, 731, 743, 744, 746, 752, 753, 754, 756, 757, 765, 771, 775, 750, 1030, 1031, 1043, 1044, 1045, 1046, 1047, 1048, 1049, 1051, 1194, 1052, 1055, 1057, 1058, 1059, 1062, 1063, 1064, 1065, 1066, 1067, 1069, 1070, 1071, 1072, 1092, 1111, 1125, 1147, 1193, 1199, 1203, 1206, 1209, 1214, 1220, 1223, 1224, 1230, 1233, 1237, 1249, 1251, 1252, 1253, 1270, 1257, 1258, 1259, 1260, 1261, 1262, 1268, 1269, 1271, 1272, 1273, 1278, 1279, 1282, 1283, 1289, 1307, 1276, 1284, 1293, 1298, 1308, 1309, 1310, 1313, 1322, 1323, 1327, 1336, 1337, 1341, 1357, 1358, 1367, 1369, 1380, 1390, 1391, 1397, 1399, 1413, 1291, 1411, 1412, 1415, 1424, 1429, 1430, 1432, 1433, 1440, 1447, 1442, 1449, 1450, 1452, 1453, 1476, 1478, 1504, 1509, 1554, 1513, 1580, 1581, 1582, 1583, 1584, 1483, 1484, 1493, 1593, 1600, 1609, 1635, 1637, 1638, 1650, 1652, 1654, 1655, 1709, 1711, 1720, 1686, 1688, 1690, 1722, 1731]),
    ('Solver', 'Structural solver', [370, 371, 372, 373, 374, 375, 376, 377, 378, 379, 380, 381, 382, 383, 384, 385, 386, 387, 388, 389, 390, 391, 392, 393, 394, 395, 396, 397, 398, 399, 400, 401, 402, 403, 404, 405, 406, 408, 409, 410, 411, 412, 413, 414, 415, 416, 417, 418, 419, 420, 421, 422, 423, 424, 425, 426, 427, 428, 429, 430, 431, 432, 433, 434, 435, 436, 455, 457, 458, 459, 460, 461, 462, 463, 464, 465, 469, 470, 477, 484, 485, 486, 488, 489, 490, 491, 492, 493, 495, 496, 497, 498, 499, 500, 502, 504, 505, 506, 507, 508, 509, 510, 511, 512, 513, 514, 516, 518, 519, 520, 521, 522, 523, 524, 525, 526, 527, 528, 529, 532, 533, 534, 537, 539, 540, 541, 542, 543, 544, 545, 546, 547, 548, 549, 551, 552, 553, 554, 555, 556, 557, 558, 559, 560, 561, 562, 563, 564, 565, 566, 567, 568, 569, 570, 571, 572, 573, 574, 575, 576, 577, 578, 579, 580, 581, 582, 583, 584, 585, 586, 587, 588, 589, 590, 591, 592, 593, 594, 595, 596, 597, 598, 599, 600, 601, 602, 603, 604, 605, 606, 607, 608, 609, 610, 611, 612, 613, 614, 615, 616, 617, 618, 619, 620, 621, 622, 623, 624, 625, 626, 627, 628, 629, 630, 631, 632, 633, 634, 635, 636, 637, 638, 639, 640, 641, 642, 643, 644, 645, 646, 647, 648, 649, 650, 651, 652, 653, 654, 655, 656, 657, 658, 659, 660, 661, 662, 663, 664, 665, 666, 667, 668, 669, 670, 671, 672, 673, 674, 675, 676, 677, 678, 679, 680, 681, 682, 683, 684, 685, 686, 687, 688, 689, 690, 691, 693, 694, 695, 696, 703, 708, 709, 719, 732, 739, 740, 742, 747, 748, 762, 763, 767, 774, 779, 780, 783, 789, 796, 797, 798, 841, 842, 843, 844, 845, 846, 847, 850, 889, 973, 975, 982, 983, 1010, 1011, 1013, 1014, 1015, 1016, 1017, 1018, 1019, 1020, 1028, 1038, 1039, 1040, 1041, 1042, 1050, 1053, 1054, 1061, 1068, 1073, 1074, 1097, 1112, 1113, 1120, 1121, 1122, 1134, 1141, 1142, 1144, 1159, 1160, 1210, 1211, 1213, 1246, 1254, 1255, 1256, 1321, 1437, 1448, 1575, 1576, 1577, 1578, 1579, 1614, 1615, 1619, 1628, 1632, 1633, 1639, 1640, 1641, 1642, 1643, 1645, 1651, 1653, 1656, 1657, 1658, 1659, 1660, 1661, 1662, 1663, 1664, 1665, 1666, 1667, 1668, 1669, 1670, 1671, 1672, 1673, 1674, 1675, 1678, 1679, 1680, 1681, 1687, 1692, 1694, 1698, 1699, 1721, 1723, 1724, 1727, 1728, 1732, 1736, 1737]),
    ('Solver', 'Parallel and GPU', [16, 100, 101, 236, 1128, 1129, 1185, 1132, 1133, 1594, 1601]),
    ('Data', 'Meshing and mesh formats', [10, 11, 12, 13, 14, 15, 102, 103, 108, 115, 118, 119, 131, 132, 133, 231, 232, 233, 234, 235, 306, 324, 325, 327, 342, 343, 348, 438, 439, 441, 1087, 1090, 1091, 1093, 1094, 1095, 1096, 1098, 1099, 1127, 1135, 1136, 1137, 1138, 1139, 1157, 1158, 1229, 1231, 1232, 1238, 1266, 1267, 1285, 1300, 1319, 1325, 1328, 1342, 1347, 1348, 1375, 1377, 1383, 1571, 1497, 1523, 1527, 1534, 1535, 1538, 1539, 1541, 1542, 1548, 1550, 1606, 1676, 1708, 1710, 1712, 1715, 1726]),
    ('Data', 'Post-processing and output', [70, 71, 72, 73, 74, 109, 116, 117, 123, 124, 238, 476, 1145, 1733, 1735]),
    ('Data', 'Design studies and optimisation', [95, 137, 249, 260, 268, 297, 310, 315, 329, 339, 697, 698, 699, 700, 701, 702, 705, 706, 713, 714, 715, 716, 717, 718, 727, 728, 733, 734, 735, 722, 726, 777, 778, 782, 784, 791, 741, 745, 776, 781, 758, 766, 770, 749, 894, 895, 1101, 1292, 1302, 1572, 1573]),
    ('Use', 'Command line, Python and API', [5, 80, 81, 82, 83, 84, 85, 104, 120, 121, 122, 239, 240, 241, 307, 328, 1102, 1103, 1107, 1108, 1275, 1109, 1110, 1117, 1119, 1123, 1140, 1215, 1277, 1216, 1320, 1329, 1472, 1522]),
    ('Use', 'Claude and the MCP server', [90, 91, 92, 93, 94, 145, 146, 147, 148, 149, 150, 265, 267, 270, 271, 272, 273, 274, 275, 287, 288, 862, 997, 998, 999, 1001, 1002, 1021, 1022, 1023, 1024, 1025, 1026, 1027, 1029, 1032, 1033, 1034, 1035, 1036, 1037, 1060, 1075, 1076, 1077, 1078, 1079, 1080, 1081, 1082, 1083, 1088, 1089, 1100, 1105, 1106, 1114, 1115, 1116, 1118, 1124, 1126, 1143, 1247, 1248, 1250, 1264, 1265, 1281, 1294, 1306, 1297, 1334, 1301, 1303, 1304, 1305, 1355, 1359, 1362, 1365, 1456, 1457, 1458, 1459, 1460, 1461, 1462, 1463, 1464, 1465, 1470, 1479, 1480, 1481, 1608, 1613, 1595, 1603, 1626, 1677, 1685, 1725]),
    ('Use', 'Studio desktop app', [140, 141, 142, 143, 144, 261, 262, 263, 447, 449, 456, 475, 800, 801, 802, 803, 804, 805, 806, 807, 808, 809, 810, 811, 812, 814, 815, 816, 817, 818, 819, 820, 821, 822, 823, 824, 825, 826, 827, 828, 829, 831, 832, 833, 834, 835, 836, 837, 838, 848, 852, 888, 890, 891, 892, 893, 974, 976, 977, 978, 979, 980, 981, 984, 985, 986, 987, 988, 989, 990, 991, 992, 993, 994, 995, 996, 1000, 1003, 1004, 1005, 1006, 1007, 1008, 1009, 1012, 1146, 1148, 1149, 1150, 1151, 1152, 1153, 1161, 1164, 1364, 1370, 1372, 1382, 1385, 1389, 1381, 1402, 1403, 1421, 1422, 1423, 1435, 1466, 1467, 1468, 1469, 1616, 1521, 1532, 1546, 1592, 1596, 1597, 1599, 1716, 1689, 1734]),
    ('Use', 'Retired: the hand-navigated Studio', [151, 264, 266, 293, 448, 813, 830]),
    ('Project', 'Quality, docs and validation', [1, 2, 4, 6, 96, 125, 269, 723, 736, 737, 759, 760, 761, 764, 768, 769, 793, 794, 795, 772, 839, 840, 785, 786, 787, 788, 790, 792, 773, 751, 755, 849, 851, 853, 854, 855, 856, 857, 858, 859, 860, 861, 863, 864, 865, 866, 867, 868, 869, 870, 871, 872, 873, 874, 875, 876, 877, 878, 879, 880, 881, 882, 883, 884, 885, 886, 887, 966, 967, 968, 969, 970, 971, 972, 1056, 1084, 1085, 1086, 1104, 1156, 1162, 1163, 1184, 1186, 1187, 1188, 1189, 1190, 1191, 1195, 1196, 1197, 1198, 1200, 1201, 1202, 1204, 1205, 1207, 1208, 1212, 1219, 1235, 1236, 1239, 1240, 1241, 1242, 1243, 1244, 1245, 1318, 1311, 1343, 1353, 1366, 1371, 1398, 1401, 1404, 1405, 1406, 1407, 1418, 1471, 1533, 1540, 1713, 1714]),
]

seen = {}
for _, name, ids in CATEGORIES:
    for n in ids:
        if n in seen:
            sys.exit(f"F-{n:03d} is in both '{seen[n]}' and '{name}'")
        if n not in status:
            sys.exit(f"F-{n:03d} in '{name}' is not in roadmap.json")
        seen[n] = name
other = sorted(set(status) - set(seen))
cats = list(CATEGORIES)
if other:
    sys.exit("not in a category (add to CATEGORIES): " + ", ".join(f"F-{n:03d}" for n in other))

STYLE = """
    :root { --ink:#1f2328; --mute:#59636e; --done:#1a7f4b; --part:#d4a72c; --todo:#d0d7de; --bg:#ffffff; }
    @media (prefers-color-scheme: dark) {
      :root { --ink:#f0f3f6; --mute:#9198a1; --done:#3fb97a; --part:#e0b341; --todo:#3d444d; --bg:#0d1117; }
    }
    text { font-family: -apple-system, "Segoe UI", Helvetica, Arial, sans-serif; fill: var(--ink); }
    .big { font-size: 34px; font-weight: 700; }
    .sub { font-size: 15px; fill: var(--mute); }
    .lab { font-size: 14px; font-weight: 600; }
    .row { font-size: 14px; }
    .num { font-size: 13px; fill: var(--mute); }
    .fam { font-size: 12px; font-weight: 700; letter-spacing: 0.08em; fill: var(--mute); }"""
DEFS = """  <defs>
    <pattern id="h" width="8" height="8" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">
      <rect width="8" height="8" fill="var(--part)"/>
      <rect width="3" height="8" fill="var(--bg)" opacity="0.35"/>
    </pattern>
%s
  </defs>"""


def counts(ids):
    c = Counter(status[n] for n in ids)
    return c["done"], c["partial"], c["todo"]


STALE = []


def write(name, text):
    path = root / "docs" / name
    if CHECK:
        if not path.is_file() or path.read_bytes() != text.encode("utf-8"):
            STALE.append(name)
        return
    with open(path,"w", encoding="utf-8", newline="\n") as f:
        f.write(text)


# ---- overall bar
done, partial, todo = counts(status)
total = done + partial + todo
W, X0, BAR_W, BAR_Y, BAR_H = 720, 24, 672, 78, 44
wd, wp = BAR_W * done / total, BAR_W * partial / total
wt = BAR_W - wd - wp
pct = round(100 * done / total)
clip = f'    <clipPath id="r"><rect x="{X0}" y="{BAR_Y}" width="{BAR_W}" height="{BAR_H}" rx="6"/></clipPath>'
write("roadmap-progress.svg", f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W} 176" width="{W}" role="img" aria-labelledby="t d">
  <title id="t">Roadmap progress</title>
  <desc id="d">{done} of {total} roadmap items are done, {partial} are partly done and {todo} are not started.</desc>
  <style>{STYLE}
  </style>
  <rect width="{W}" height="176" fill="var(--bg)"/>
{DEFS % clip}
  <text x="{X0}" y="40" class="big">{pct}% done</text>
  <text x="{X0 + 196}" y="40" class="sub">{done} of {total} roadmap items finished, {partial} more under way</text>
  <g clip-path="url(#r)">
    <rect x="{X0}" y="{BAR_Y}" width="{wd:.1f}" height="{BAR_H}" fill="var(--done)"/>
    <rect x="{X0 + wd:.1f}" y="{BAR_Y}" width="{wp:.1f}" height="{BAR_H}" fill="url(#h)"/>
    <rect x="{X0 + wd + wp:.1f}" y="{BAR_Y}" width="{wt:.1f}" height="{BAR_H}" fill="var(--todo)"/>
  </g>
  <text x="{X0}" y="{BAR_Y + BAR_H + 26}" class="lab">Done</text>
  <text x="{X0}" y="{BAR_Y + BAR_H + 44}" class="num">{done}</text>
  <text x="{X0 + wd:.1f}" y="{BAR_Y + BAR_H + 26}" class="lab">Partly done</text>
  <text x="{X0 + wd:.1f}" y="{BAR_Y + BAR_H + 44}" class="num">{partial}</text>
  <text x="{X0 + BAR_W}" y="{BAR_Y + BAR_H + 26}" class="lab" text-anchor="end">Not started</text>
  <text x="{X0 + BAR_W}" y="{BAR_Y + BAR_H + 44}" class="num" text-anchor="end">{todo}</text>
</svg>
""")

# ---- per-category bars: every row is scaled to its own total, so rows compare as shares
TRK_X, TRK_W, ROW_H, BAR = 262, 360, 30, 14
FAMILY = {"Solver": "THE SOLVER", "Data": "MESHES, RESULTS AND DESIGN", "Use": "HOW YOU USE IT",
          "Project": "THE PROJECT"}
y, rows, last = 24, [], None
clips = []
for k, (fam, name, ids) in enumerate(cats):
    d, p, t = counts(ids)
    n = d + p + t
    if fam != last:
        y += 14 if last else 0
        rows.append(f'  <text x="{X0}" y="{y}" class="fam">{FAMILY[fam]}</text>')
        y += 22
        last = fam
    by = y - 11
    wd_, wp_ = TRK_W * d / n, TRK_W * p / n
    wt_ = TRK_W - wd_ - wp_
    clips.append(f'    <clipPath id="c{k}"><rect x="{TRK_X}" y="{by}" width="{TRK_W}" height="{BAR}" rx="3"/></clipPath>')
    rows.append(
        f'  <text x="{X0}" y="{y}" class="row">{name}</text>\n'
        f'  <g clip-path="url(#c{k})">\n'
        f'    <rect x="{TRK_X}" y="{by}" width="{wd_:.1f}" height="{BAR}" fill="var(--done)"/>\n'
        f'    <rect x="{TRK_X + wd_:.1f}" y="{by}" width="{wp_:.1f}" height="{BAR}" fill="url(#h)"/>\n'
        f'    <rect x="{TRK_X + wd_ + wp_:.1f}" y="{by}" width="{wt_:.1f}" height="{BAR}" fill="var(--todo)"/>\n'
        f'  </g>\n'
        f'  <text x="{TRK_X + TRK_W + 14}" y="{y}" class="num">{d} of {n} done</text>'
    )
    y += ROW_H
H = y + 40
W2 = TRK_X + TRK_W + 14 + 110
rows.append(
    f'  <text x="{X0}" y="{y + 14}" class="num">Each bar is scaled to its own item count: green is done, '
    f'hatched is partly done, grey is not started.</text>'
)
desc = "; ".join(f"{n}: {counts(i)[0]} of {sum(counts(i))} done" for _, n, i in cats)
write("roadmap-categories.svg", f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W2} {H}" width="{W2}" role="img" aria-labelledby="t d">
  <title id="t">Roadmap progress by area</title>
  <desc id="d">Done, partly done and not started roadmap items in each of {len(cats)} areas. {desc}.</desc>
  <style>{STYLE}
  </style>
  <rect width="{W2}" height="{H}" fill="var(--bg)"/>
{DEFS % chr(10).join(clips)}
{chr(10).join(rows)}
</svg>
""")
print(f"done {done}, partial {partial}, todo {todo}, total {total}; {len(cats)} categories")
if STALE:
    sys.exit("differs from what roadmap_progress.py writes (run it without --check): " + ", ".join("docs/" + n for n in STALE))
