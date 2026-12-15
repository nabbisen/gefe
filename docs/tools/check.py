#!/usr/bin/env python3
"""Consistency check for the project pages. Reads only the Markdown files.

Usage: python3 docs/tools/check.py <repo-root>

Checks that identifiers are defined once and in order, that every reference
resolves, that the requirements page and the matrix agree, that ADR headers,
the ADR index and the answers in Open Decisions agree, that every page is in the
book's summary, and that the numbers stated in the pages match the tables.

Exit status 1 when a problem is found.
"""
import collections
import pathlib
import re
import sys

ROOT = pathlib.Path(sys.argv[1]).resolve()
SRC = ROOT / "docs" / "src"
P = SRC / "project"
AREAS = "PRN CON ARC ENG GA GP EVL SR GRD JOB REP TEL ART CLI API VIS REV INT SAF VER QLT DOC".split()
EXPECT = {"D": 14, "Q": 47, "X": 38, "TH": 49, "R": 37, "N": 12}
# Threats up to this number are defined in the threat inventory of stage S1; later ones in the threat model.
TH_INVENTORY = 39
# Design questions up to this number have to be answered by an ADR.
ANSWERED_THROUGH = 39
problems = []


def bad(msg):
    problems.append(msg)


def read(path):
    return path.read_text(encoding="utf-8")


req_md = read(P / "requirements.md")
rtm_md = read(P / "traceability.md")
dec_md = read(P / "open-decisions.md")
thr_md = read(P / "threat-inventory.md")
rsk_md = read(P / "risk-register.md")
inv_md = read(P / "inventory.md")
ivg_md = read(P / "investigation.md")
arc_md = read(SRC / "design" / "architecture.md")
rev_md = read(SRC / "design" / "security-review.md")
thm_md = read(SRC / "design" / "threat-model.md")
adr_index = read(SRC / "adr" / "README.md")
summary_md = read(SRC / "SUMMARY.md")

AREA_RE = "(?:%s)" % "|".join(AREAS)

# ---- 1. requirement rows in both pages
req_rows = collections.OrderedDict()
for m in re.finditer(r"^\| (%s-\d\d) \| \*\*(.+?)\.\*\* (.*?) \| ([^|]+?) \| ([^|]+?) \|$" % AREA_RE, req_md, re.M):
    rid, title, text, origin, status = m.groups()
    if rid in req_rows:
        bad("requirements: duplicate row %s" % rid)
    req_rows[rid] = dict(title=title, origin=origin.strip(), status=status.strip())

rtm_rows = collections.OrderedDict()
for m in re.finditer(r"^\| (%s-\d\d) \| ([^|]+?) \| ([^|]*?) \| ([^|]*?) \| ([^|]*?) \| ([^|]*?) \| ([^|]*?) \| ([^|]*?) \| ([^|]*?) \|$" % AREA_RE, rtm_md, re.M):
    rid, title, sources, design, adr, decisions, milestone, verify, tests = m.groups()
    if rid in rtm_rows:
        bad("traceability: duplicate row %s" % rid)
    rtm_rows[rid] = dict(title=title.strip(), sources=sources, design=design, adr=adr, decisions=decisions, milestone=milestone, verify=verify)

if list(req_rows) != list(rtm_rows):
    only_r = [i for i in req_rows if i not in rtm_rows]
    only_t = [i for i in rtm_rows if i not in req_rows]
    bad("ID sets or order differ: only in requirements %s, only in matrix %s" % (only_r, only_t))
for rid, r in req_rows.items():
    t = rtm_rows.get(rid)
    if t and t["title"] != r["title"]:
        bad("%s: titles differ: %r / %r" % (rid, r["title"], t["title"]))
REQ = set(req_rows)

# ---- 2. definitions of the other identifiers
defs = collections.defaultdict(list)
for m in re.finditer(r"^### (D-\d\d): ", dec_md, re.M):
    defs["D"].append(m.group(1))
for m in re.finditer(r"^\| (Q-\d\d) \| ", dec_md, re.M):
    defs["Q"].append(m.group(1))
for m in re.finditer(r"^\| (X-\d\d) \| ", dec_md, re.M):
    defs["X"].append(m.group(1))
for m in re.finditer(r"^\| (TH-\d\d) \| ", thr_md, re.M):
    defs["TH"].append(m.group(1))
if len(defs["TH"]) != TH_INVENTORY:
    bad("threat inventory: %d threats, expected %d" % (len(defs["TH"]), TH_INVENTORY))
# The threat model takes up every threat once, and defines those that it adds.
thm_rows = re.findall(r"^\| (TH-\d\d) \| ", thm_md[thm_md.index("## Threats and answers"):thm_md.index("## The six gaps of the inventory")], re.M)
if sorted(thm_rows) != ["TH-%02d" % i for i in range(1, EXPECT["TH"] + 1)]:
    bad("threat model: its rows are not TH-01..%02d, each once: %s" % (EXPECT["TH"], sorted(thm_rows)))
defs["TH"] += sorted(t for t in set(thm_rows) if int(t[3:]) > TH_INVENTORY)
for m in re.finditer(r"^### (R-\d\d): ", rsk_md, re.M):
    defs["R"].append(m.group(1))
for m in re.finditer(r"^\| (N-\d\d) \| ", req_md, re.M):
    defs["N"].append(m.group(1))
for k, n in EXPECT.items():
    want = ["%s-%02d" % (k, i) for i in range(1, n + 1)]
    # Risks are grouped by kind, so a later risk can stand before an earlier one.
    got = sorted(defs[k]) if k == "R" else defs[k]
    if got != want:
        bad("%s: defined %s, expected %s-01..%02d" % (k, defs[k], k, n))
    if len(defs[k]) != len(set(defs[k])):
        bad("%s: an identifier is defined twice" % k)
DEFINED = REQ | {i for v in defs.values() for i in v}

# risk overview rows and D summary rows must match the definitions
ov = re.findall(r"^\| (R-\d\d) \| [^|]+ \| [^|]+ \| [^|]+ \| [^|]+ \|$", rsk_md, re.M)
if ov != defs["R"]:
    bad("risk overview rows %s differ from risk entries %s" % (ov, defs["R"]))
dsum = re.findall(r"^\| \d \| (D-\d\d) \| ", dec_md, re.M)
if dsum != defs["D"]:
    bad("decision summary rows %s differ from decision entries" % dsum)

# ---- 3. every reference resolves
REF = re.compile(r"(?<![A-Za-z0-9-])((?:%s|D|Q|X|TH|R|N)-\d\d)(?![0-9A-Za-z])" % AREA_RE)
pages = sorted(SRC.rglob("*.md"))
files = pages + [ROOT / "ROADMAP.md", ROOT / "README.md", ROOT / "CHANGELOG.md", ROOT / "rfcs" / "README.md"]
refcount = 0
used = collections.Counter()
for f in files:
    text = read(f)
    for m in REF.finditer(text):
        refcount += 1
        used[m.group(1)] += 1
        if m.group(1) not in DEFINED:
            line = text.count("\n", 0, m.start()) + 1
            bad("%s:%d: unknown reference %s" % (f.relative_to(ROOT), line, m.group(1)))

# ---- 4. citation keys
keys = set(re.findall(r"^\| ([A-Z][A-Za-z0-9.§-]*) \| [^|]+ \| [^|]+ \| [^|]+ \| [^|]+ \|$", rtm_md[rtm_md.index("## Backward"):rtm_md.index("## SRC-C identifiers")], re.M))
keys -= {"Key"}
keys |= {"A%d" % i for i in range(1, 12)}
KEY = re.compile(r"(?<![A-Za-z0-9.§-])(A\d{1,2}(?:§\d|q)?|B\d{1,2}|C\d\.\d|C0|T\d|TP|RULES-[GRUW])(?![A-Za-z0-9§])")
keyrefs = 0
for f in files:
    text = read(f)
    # code spans and fenced blocks are not citations
    stripped = re.sub(r"```.*?```", lambda m: "\n" * m.group(0).count("\n"), text, flags=re.S)
    stripped = re.sub(r"`[^`\n]*`", "", stripped)
    for m in KEY.finditer(stripped):
        k = m.group(1)
        keyrefs += 1
        if k not in keys:
            line = stripped.count("\n", 0, m.start()) + 1
            bad("%s:%d: unknown citation key %s" % (f.relative_to(ROOT), line, k))

# ---- 5. conflicts and questions refer to each other
x_to_q = collections.defaultdict(set)
for m in re.finditer(r"^\| (X-\d\d) \| [^|]+ \| [^|]+ \| ([^|]+) \|$", dec_md, re.M):
    for q in re.findall(r"Q-\d\d", m.group(2)):
        x_to_q[m.group(1)].add(q)
q_to_x = collections.defaultdict(set)
q_answer = {}
for m in re.finditer(r"^\| (Q-\d\d) \| [^|]+ \| [^|]+ \| ([^|]+) \| ([^|]+) \|$", dec_md, re.M):
    for x in re.findall(r"X-\d\d", m.group(2)):
        q_to_x[m.group(1)].add(x)
    q_answer[m.group(1)] = m.group(3).strip()
if sorted(q_answer) != sorted(defs["Q"]):
    bad("question rows without the five columns: %s" % sorted(set(defs["Q"]) - set(q_answer)))
for x, qs in x_to_q.items():
    for q in qs:
        if x not in q_to_x[q]:
            bad("%s is settled by %s, but %s does not list it" % (x, q, q))
for q, xs in q_to_x.items():
    for x in xs:
        if q not in x_to_q[x]:
            bad("%s lists %s, but %s is not settled by it" % (q, x, x))

# ---- 6. threat gaps
gap_rows = set(re.findall(r"^\| (TH-\d\d) \| [^|]+ \| [^|]+ \| [^|]*Gap[^|]* \|$", thr_md, re.M))
m = re.search(r"Answers for the gaps of section 5: ([^.]+)\.", thr_md)
gap_list = set(re.findall(r"TH-\d\d", m.group(1))) if m else set()
if gap_rows != gap_list:
    bad("threat gaps: rows %s, list %s" % (sorted(gap_rows), sorted(gap_list)))

# ---- 7. ADRs: headers, index, answers, matrix column
adrs = collections.OrderedDict()
q_adrs = collections.defaultdict(list)
x_adrs = collections.defaultdict(list)
req_adrs = collections.defaultdict(list)
for f in sorted((SRC / "adr").glob("[0-9][0-9][0-9][0-9]-*.md")):
    text = read(f)
    num = f.name[:4]
    m = re.match(r"# ADR-(\d{4}): (.+)\n", text)
    if not m or m.group(1) != num:
        bad("%s: the first line is not '# ADR-%s: title'" % (f.name, num))
        continue
    head = text[:text.index("\n## ")] if "\n## " in text else text

    def header(name, head=head):
        h = re.search(r"^- \*\*%s:\*\* (.*)$" % name, head, re.M)
        return h.group(1) if h else None

    status, owner = header("Status"), header("Decision owner")
    if not status or not re.fullmatch(r"Proposed|Accepted|Rejected|Superseded by ADR-\d{4}", status):
        bad("%s: bad or missing status %r" % (f.name, status))
    if not header("Date") or not owner:
        bad("%s: date or decision owner missing" % f.name)
    owner_word = (owner or "").split(".")[0].strip()
    if owner_word not in ("Owner", "Architect"):
        bad("%s: the decision owner starts with %r, expected Owner or Architect" % (f.name, owner_word))
    for q in re.findall(r"\bQ-\d\d\b", header("Answers") or ""):
        q_adrs[q].append(num)
    for x in re.findall(r"\bX-\d\d\b", header("Answers") or ""):
        x_adrs[x].append(num)
    for i in re.findall(r"\b%s-\d\d\b" % AREA_RE, header("Requirements") or ""):
        req_adrs[i].append(num)
    if "## Decision\n" not in text or "## Context\n" not in text:
        bad("%s: Context or Decision section missing" % f.name)
    adrs[num] = dict(file=f.name, title=m.group(2), status=status, owner=owner_word)

# a point that a later ADR changes is named on both sides
partly_by = collections.defaultdict(set)
partly = collections.defaultdict(set)
for f in sorted((SRC / "adr").glob("[0-9][0-9][0-9][0-9]-*.md")):
    text = read(f)
    head = text[:text.index("\n## ")] if "\n## " in text else text
    for name, store in (("Superseded in part by", partly_by), ("Supersedes in part", partly)):
        h = re.search(r"^- \*\*%s:\*\* (.*)$" % name, head, re.M)
        if h:
            store[f.name[:4]] |= set(re.findall(r"\[ADR-(\d{4})\]\(", h.group(1)))
for old, news in partly_by.items():
    if adrs.get(old, {}).get("status") != "Accepted":
        bad("ADR-%s: 'Superseded in part by' on a record that is not Accepted" % old)
    for new in news:
        if old not in partly.get(new, ()):
            bad("ADR-%s says it is superseded in part by ADR-%s, which does not say 'Supersedes in part' ADR-%s" % (old, new, old))
for new, olds in partly.items():
    for old in olds:
        if new not in partly_by.get(old, ()):
            bad("ADR-%s says it supersedes ADR-%s in part, which does not name it" % (new, old))
        if int(old) >= int(new):
            bad("ADR-%s supersedes in part a record that is not earlier: ADR-%s" % (new, old))

index_rows = collections.OrderedDict()
for m in re.finditer(r"^\| \[(\d{4})\]\(([^)]+)\) \| ([^|]+?) \| ([^|]+?) \| ([^|]+?) \|$", adr_index, re.M):
    index_rows[m.group(1)] = dict(file=m.group(2), title=m.group(3), status=m.group(4), owner=m.group(5))
if list(index_rows) != list(adrs):
    bad("ADR index rows %s differ from ADR files %s" % (list(index_rows), list(adrs)))
for num, a in adrs.items():
    r = index_rows.get(num)
    if r and (r["file"], r["title"], r["status"], r["owner"]) != (a["file"], a["title"], a["status"], a["owner"]):
        bad("ADR index row %s differs from the file: %r / %r" % (num, r, a))

for q in defs["Q"]:
    answer = q_answer.get(q, "")
    listed = re.findall(r"\[(\d{4})\]\(", answer)
    if listed != q_adrs.get(q, []):
        bad("%s: Open Decisions lists the answers %s, the ADR headers say %s" % (q, listed, q_adrs.get(q, [])))
    if int(q[2:]) <= ANSWERED_THROUGH and not q_adrs.get(q):
        bad("%s is not answered by any ADR" % q)
    if not q_adrs.get(q) and not answer.startswith("Open"):
        bad("%s: no ADR answers it, and its row does not say Open" % q)
for x, nums in x_adrs.items():
    if x not in defs["X"]:
        bad("an ADR settles unknown conflict %s" % x)
    for num in nums:
        # the conflict has to be routed to a question that the same ADR answers
        if not any(num in q_adrs.get(q, []) for q in x_to_q.get(x, ())):
            bad("ADR-%s settles %s, which Open Decisions routes to %s" % (num, x, sorted(x_to_q.get(x, ()))))
for x, qs in x_to_q.items():
    for q in qs:
        if q_adrs.get(q) and not x_adrs.get(x):
            bad("%s is routed to %s, which is answered, but no ADR names %s in its Answers line" % (x, q, x))
for rid, t in rtm_rows.items():
    listed = re.findall(r"\[(\d{4})\]\(", t["adr"])
    if listed != req_adrs.get(rid, []):
        bad("%s: the matrix lists ADRs %s, the ADR headers say %s. Run generate.py" % (rid, listed, req_adrs.get(rid, [])))

# references to the numbered checks of the two evidence tables
def evidence_rows(text, name):
    ev = text[text.index("## Evidence"):text.index("### Not verified")]
    rows = [int(n) for n in re.findall(r"^\| (\d+) \| ", ev, re.M)]
    if rows != list(range(1, len(rows) + 1)):
        bad("%s: evidence rows are not numbered 1..n: %s" % (name, rows))
    return rows


EVIDENCE = {"architecture.md": evidence_rows(arc_md, "architecture"), "security-review.md": evidence_rows(rev_md, "security-review")}
check_refs = 0
for f in files:
    text = read(f)
    cited = set()
    for m in re.finditer(r"(architecture|security-review)\.md#evidence\), checks? (\d+)(?:(?:,| and| to) (\d+))*", text):
        page = m.group(1) + ".md"
        cited.add(page)
        for n in re.findall(r"\d+", m.group(0).split("), ", 1)[1]):
            check_refs += 1
            if int(n) not in EVIDENCE[page]:
                bad("%s: reference to check %s, which %s does not have" % (f.relative_to(ROOT), n, page))
    if f.parent.name not in ("adr", "design"):
        continue
    # "(check N)" without a page: the file's own table, or the one table that the file cites.
    if f.name in EVIDENCE:
        cited = {f.name}
    for m in re.finditer(r"\(check (\d+)\)|\(checks (\d+) (?:and|to) (\d+)\)", text):
        if len(cited) != 1:
            line = text.count("\n", 0, m.start()) + 1
            bad("%s:%d: %s does not say which evidence table it means: the file cites %s" % (
                f.relative_to(ROOT), line, m.group(0), sorted(cited) or "none"))
            continue
        page = next(iter(cited))
        for n in [g for g in m.groups() if g]:
            check_refs += 1
            if int(n) not in EVIDENCE[page]:
                bad("%s: reference to check %s, which %s does not have" % (f.relative_to(ROOT), n, page))

# ---- 8. every page is in the book's summary
linked = set(re.findall(r"\]\(([^)]+\.md)\)", summary_md))
for f in pages:
    rel = f.relative_to(SRC).as_posix()
    if rel != "SUMMARY.md" and rel not in linked:
        bad("%s is not in SUMMARY.md" % rel)
for rel in linked:
    if not (SRC / rel).exists():
        bad("SUMMARY.md links %s, which does not exist" % rel)

# ---- 9. numbers
status = collections.Counter(r["status"].split(" ")[0] for r in req_rows.values())


def oclass(o):
    return "Architect" if o == "Architect" else ("Owner" if "Owner" in o else "Proposal")


origin = collections.Counter(oclass(r["origin"]) for r in req_rows.values())
total = len(req_rows)
baseline = status["Binding"] + status["Keep"] + status["Add"]
phase1 = sum(1 for i, t in rtm_rows.items() if t["milestone"].strip().rstrip("+") in ("M1", "M2", "M3") and req_rows[i]["status"].split(" ")[0] in ("Binding", "Keep", "Add"))
untestable = len(re.findall(r"^\| [A-Z]+-\d\d(?:, [A-Z]+-\d\d)* \| [^|]+ \| [^|]+ \| [^|]+ \|$", req_md[req_md.index("## Requirements that cannot be tested as written"):req_md.index("## Acceptance criteria")], re.M))
th_src = len(re.findall(r"^\| TH-\d\d \| ", thr_md[thr_md.index("## 4. Threats named by the sources"):thr_md.index("## 5. Threats no source names")], re.M))
th_add = TH_INVENTORY - th_src

NUM = {
    "requirements": total, "baseline": baseline,
    "Binding": status["Binding"], "Keep": status["Keep"], "Add": status["Add"], "Change": status["Change"],
    "Decide": status["Decide"], "Backlog": status["Backlog"], "Decline": status["Decline"],
    "owner": origin["Owner"], "proposal": origin["Proposal"], "architect": origin["Architect"],
    "D": len(defs["D"]), "Q": len(defs["Q"]), "X": len(defs["X"]), "TH": len(defs["TH"]), "R": len(defs["R"]), "N": len(defs["N"]),
    "th_src": th_src, "th_add": th_add, "phase1": phase1, "untestable": untestable, "gaps": len(gap_rows), "keys": len(keys) - 11,
}


def expect(name, text, pattern, value):
    m = re.search(pattern, text)
    if not m:
        bad("%s: statement not found: %s" % (name, pattern))
    elif int(m.group(1)) != value:
        bad("%s: says %s, computed %d (%s)" % (name, m.group(1), value, pattern))


# The report pages of stage S1, and the text of a request that the owner has decided,
# keep the numbers of their time. They are compared with these snapshots.
S1 = dict(requirements=297, baseline=252, Binding=74, Keep=151, Add=27, Change=5, Decide=20, Backlog=18, Decline=2,
          owner=77, proposal=193, architect=27, untestable=16, keys=105,
          D=11, Q=41, X=38, TH=39, R=29, N=12, th_src=NUM["th_src"], th_add=NUM["th_add"])
AT_DECISION = dict(requirements=298, baseline=256)

expect("open-decisions", dec_md, r"\| Owner decision \(D\) .*\| (\d+) \|", NUM["D"])
expect("open-decisions", dec_md, r"\| Design question \(Q\) .*\| (\d+) \|", NUM["Q"])
expect("open-decisions", dec_md, r"\| Conflicting assumption \(X\) .*\| (\d+) \|", NUM["X"])
expect("open-decisions", dec_md, r"Six of the (\d+) conflicts", NUM["X"])
expect("open-decisions", dec_md, r"The proposal is the (\d+) rows marked Binding, Keep or Add", S1["baseline"])
expect("open-decisions", dec_md, r"Binding, Keep or Add, out of (\d+)", S1["requirements"])
expect("open-decisions", dec_md, r"need not read (\d+) rows", S1["requirements"])
expect("open-decisions", dec_md, r"- (\d+) rows added by the architect", S1["Add"])
expect("open-decisions", dec_md, r"- (\d+) rows where the objective is kept", S1["Change"])
expect("open-decisions", dec_md, r"- (\d+) rows recommended against", S1["Decline"])
expect("open-decisions", dec_md, r"- (\d+) rows held as backlog", S1["Backlog"])
expect("open-decisions", dec_md, r"the baseline was (\d+) of \d+ rows", AT_DECISION["baseline"])
expect("open-decisions", dec_md, r"the baseline was \d+ of (\d+) rows", AT_DECISION["requirements"])
expect("inventory", inv_md, r"\| Requirements \| (\d+) \|", S1["requirements"])
expect("inventory", inv_md, r"\| Non-goals \| (\d+) \|", S1["N"])
expect("inventory", inv_md, r"\| Owner decisions, open \| (\d+) \|", S1["D"])
expect("inventory", inv_md, r"\| Design questions, open \| (\d+) \|", S1["Q"])
expect("inventory", inv_md, r"\| Conflicting assumptions \| (\d+) \|", S1["X"])
expect("inventory", inv_md, r"\| Threats \| (\d+) \|", S1["TH"])
expect("inventory", inv_md, r"\| Risks \| (\d+) \|", S1["R"])
expect("risk-register", rsk_md, r"The baseline has (\d+) rows", NUM["baseline"])
expect("risk-register", rsk_md, r"Phases 1 and 2 of the plan alone first meet (\d+)", NUM["phase1"])
expect("risk-register", rsk_md, r"repeat (\d+) identifiers and titles", NUM["requirements"])
expect("requirements", req_md, r"Binding, Keep and Add: (\d+) of \d+", NUM["baseline"])
expect("requirements", req_md, r"Binding, Keep and Add: \d+ of (\d+)", NUM["requirements"])
expect("traceability", rtm_md, r"covers all (\d+) rows", NUM["requirements"])

table = dict((a.strip(), int(b)) for a, b in re.findall(r"^\| ([^|]+?) \| (\d+) \|(?: [^|]* \|)?$", ivg_md[ivg_md.index("### In numbers"):ivg_md.index("### Findings")], re.M))
want = {
    "Requirements": S1["requirements"], "Proposed baseline": S1["baseline"],
    "Binding": S1["Binding"], "Keep": S1["Keep"], "Add": S1["Add"], "Change": S1["Change"],
    "Decide": S1["Decide"], "Backlog": S1["Backlog"], "Decline": S1["Decline"],
    "From the owner": S1["owner"], "From a proposal only": S1["proposal"], "Added by the architect": S1["architect"],
    "Non-goals": S1["N"], "Owner decisions": S1["D"], "Design questions": S1["Q"], "Conflicting assumptions": S1["X"],
    "Threats": S1["TH"], "Named by the sources": S1["th_src"], "Added": S1["th_add"], "Risks": S1["R"],
    "Source sections traced": S1["keys"], "Requirements that cannot be tested as written": S1["untestable"],
}
for k, v in want.items():
    if table.get(k) != v:
        bad("investigation numbers: %r says %s, expected %d" % (k, table.get(k), v))
for k in table:
    if k not in want:
        bad("investigation numbers: unexpected row %r" % k)

# ---- 10. the plan, the roadmap and the matrix name the same milestones, and no record names one
plan_md = read(P / "implementation-plan.md")
road_md = read(ROOT / "ROADMAP.md")
plan_ms = collections.OrderedDict(re.findall(r"^#### (M\d+) (.+)$", plan_md, re.M))
if list(plan_ms) != ["M%d" % n for n in range(1, 14)]:
    bad("implementation plan: its milestone headings are %s, expected M1..M13" % list(plan_ms))
for where, text in (("the plan's own table", plan_md.split("#### M1 ")[0]), ("ROADMAP.md", road_md),
                    ("the load table of the matrix", rtm_md)):
    for ms, title in plan_ms.items():
        if not re.search(r"\b%s %s\b" % (ms, re.escape(title)), text):
            bad("%s does not name milestone %s %s" % (where, ms, title))
for adr_file in sorted((SRC / "adr").glob("00*.md")):
    if re.search(r"\bM(?:[1-9]|1[0-3])\b", read(adr_file).split("## Context", 1)[-1]):
        bad("%s names a milestone: a record carries no schedule" % adr_file.name)
for rid, t in rtm_rows.items():
    ms = t["milestone"].strip()
    if ms not in ("L", "—") and ms.rstrip("+") not in plan_ms:
        bad("%s: the matrix names milestone %s, which the plan does not have" % (rid, ms))


def releases(text):
    return re.findall(r"^\| (\d+\.\d+\.\d+|Later) \| (M\d+) \|", text, re.M)


if not releases(plan_md) or releases(plan_md) != releases(road_md):
    bad("the release tables of the plan and of the roadmap differ: %s / %s" % (releases(plan_md), releases(road_md)))
# every criterion of a milestone has a number of its own, counted from 1
for ms in plan_ms:
    sec = plan_md.split("#### %s " % ms, 1)[1].split("\n#### ", 1)[0].split("\n### ", 1)[0].split("\n## ", 1)[0]
    if "**Accepted when" not in sec:
        if ms != "M13":
            bad("implementation plan: %s has no acceptance criteria" % ms)
        continue
    crit = sec.split("**Accepted when", 1)[1]
    nums = [int(n) for n in re.findall(r"^(\d+)\. ", crit, re.M)]
    if nums != list(range(1, len(nums) + 1)) or not nums:
        bad("implementation plan: the criteria of %s are numbered %s" % (ms, nums))

print("requirements %d (baseline %d); by status %s; by origin %s" % (total, baseline, dict(status), dict(origin)))
print("definitions: " + ", ".join("%s %d" % (k, len(v)) for k, v in defs.items()))
print("threats named by sources %d, added %d, gaps %d; untestable rows %d; baseline rows first met in phases 1 and 2: %d; source keys %d" % (th_src, th_add, len(gap_rows), untestable, phase1, NUM["keys"]))
print("ADRs %d; questions answered %d of %d; requirements named by an ADR %d; references to evidence checks %d" % (
    len(adrs), sum(1 for q in defs["Q"] if q_adrs.get(q)), len(defs["Q"]), sum(1 for i in REQ if req_adrs.get(i)), check_refs))
print("identifier references checked: %d; citation-key references checked: %d; files: %d" % (refcount, keyrefs, len(files)))
unused = sorted(i for i in DEFINED if i not in REQ and used[i] < 2)
print("identifiers defined and never referenced elsewhere: %s" % (unused or "none"))
if problems:
    print("PROBLEMS (%d):" % len(problems))
    for p in problems:
        print("  -", p)
    sys.exit(1)
print("OK")
