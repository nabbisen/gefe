#!/usr/bin/env python3
"""Generate the requirements page, the traceability matrix and the page of traced tests.

Usage: python3 docs/tools/generate.py <repo-root>

Both pages come from the records in requirements_data.py, so they cannot disagree.
The ADR column of the matrix comes from the "Requirements" line of each ADR, and
the state of a design question from the "Answers" lines.

The test column of the matrix, and the page of traced tests, come from the trace
lines of the tests, which trace_lines.py reads. A trace line that is wrong is an
error here.

Two lists are rewritten from the ADR files as well: the index table at the end of
docs/src/adr/README.md, and the ADR entries in docs/src/SUMMARY.md.

Exit status 1 when a record or an ADR header is inconsistent. The pages are then
not fit to commit. Run check.py after a successful run.
"""
import collections
import pathlib
import re
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from requirements_data import REQS  # noqa: E402
import trace_lines  # noqa: E402

ROOT = pathlib.Path(sys.argv[1]).resolve()
OUT = ROOT / "docs" / "src" / "project"

N_D, N_Q = 14, 47
# Owner decisions that are taken, with the date of the decision.
DECIDED = {"D-01": "2026-12-14", "D-02": "2026-12-14", "D-03": "2026-12-14",
           "D-04": "2026-12-14", "D-05": "2026-12-14", "D-06": "2026-12-14",
           "D-07": "2026-12-15", "D-08": "2026-12-15", "D-09": "2026-12-15", "D-10": "2026-12-15", "D-11": "2026-12-15",
           "D-12": "2026-12-15", "D-13": "2026-12-15", "D-14": "2026-12-15"}
# The stage in which each design question is answered.
Q_STAGE = {}
for _n in range(1, N_Q + 1):
    Q_STAGE["Q-%02d" % _n] = "S2" if _n <= 23 else "S3" if _n <= 33 else "S4" if _n <= 39 else "later"
# Questions that stage S4 left open, each with the milestone whose RFC needs the answer.
Q_STAGE.update({"Q-42": "before the RFC of M10", "Q-43": "before the RFC of M8", "Q-44": "before the RFC of M3",
                "Q-45": "before the RFC of M12", "Q-46": "before the RFC of M3", "Q-47": "before the RFC of M2"})

AREAS = collections.OrderedDict([
    ("PRN", "Principles"),
    ("CON", "Constraints"),
    ("ARC", "Architecture"),
    ("ENG", "Evolutionary engine"),
    ("GA", "Genetic algorithms"),
    ("GP", "Genetic programming"),
    ("EVL", "Evaluation"),
    ("SR", "Symbolic regression"),
    ("GRD", "Guardrails and validation"),
    ("JOB", "Job execution"),
    ("REP", "Reproducibility"),
    ("TEL", "Telemetry"),
    ("ART", "Artifacts and output"),
    ("CLI", "Command line and installation"),
    ("API", "Rust API"),
    ("VIS", "Visualization and viewer"),
    ("REV", "Review, adoption and handoff"),
    ("INT", "External interfaces"),
    ("SAF", "Safety and security"),
    ("VER", "Verification"),
    ("QLT", "Performance, portability and dependencies"),
    ("DOC", "Documentation"),
])

GROUPS = [
    ("Principles and constraints", ["PRN", "CON"]),
    ("Architecture and engine", ["ARC", "ENG"]),
    ("Algorithms and representations", ["GA", "GP", "EVL", "SR"]),
    ("Governed execution", ["GRD", "JOB"]),
    ("Records", ["REP", "TEL", "ART"]),
    ("Interfaces", ["CLI", "API", "VIS", "REV", "INT"]),
    ("Qualities", ["SAF", "VER", "QLT", "DOC"]),
]

AREA_INTRO = {
    "PRN": "Principles guide every design decision. PRN-01 to PRN-14 are the owner's; the [charter](charter.md) states them in prose.",
    "CON": "Fixed by the owner, and not open to redesign.",
    "ARC": "What the architecture has to satisfy. The proposals themselves and their trade-offs are in [Architectural Proposals](architecture-proposals.md).",
    "GA": "The owner asks for a working GA first. The detail below comes almost entirely from SRC-C, which was written without the requirements, so most of it is backlog.",
    "SR": "All examples in SRC-A are symbolic regression. That makes this area the best specified, and the one most likely to bend the design toward itself (PRN-10).",
    "REP": "Every source asks for reproducibility and none defines it. Rows REP-09 to REP-13 are the architect's attempt to make the requirement exact.",
    "VIS": "The owner states that visualization matters (SRC-A, exchange 8) and names its content in task prompt 7. SRC-B treats it as optional; that reading is not followed.",
    "INT": "Whether and when gefe gets a network listener is the owner's decision D-04. Until then, the rows that describe one wait.",
    "SAF": "The threats behind these rows are in the [Threat Inventory](threat-inventory.md).",
    "DOC": "The layout of the documentation is fixed by CON-06.",
}

# (group, key, title, also-in, not-carried)
KEYS = [
    ("Owner direction", "T0", "Task prompt 0: project initialization", "Charter", ""),
    ("Owner direction", "T1", "Task prompt 1: initial investigation", "", "Instructions for this stage; met by these pages"),
    ("Owner direction", "T2", "Task prompt 2: architecture and technical design", "", ""),
    ("Owner direction", "T3", "Task prompt 3: security and quality foundations", "", ""),
    ("Owner direction", "T4", "Task prompt 4: implementation planning", "", ""),
    ("Owner direction", "T5", "Task prompt 5: begin implementation", "", ""),
    ("Owner direction", "T6", "Task prompt 6: quality assurance and release review", "", ""),
    ("Owner direction", "T7", "Task prompt 7: visualization and governance", "", ""),
    ("Owner direction", "T8", "Task prompt 8: ongoing development", "", ""),
    ("Owner direction", "TP", "Guidance that accompanies the task prompts", "", ""),
    ("Owner direction", "RULES-G", "General rules", "Charter", ""),
    ("Owner direction", "RULES-R", "Rust rules", "", ""),
    ("Owner direction", "RULES-U", "GUI rules", "", "The detailed test procedure (window capture, input automation); it applies when GUI work starts"),
    ("Owner direction", "RULES-W", "Local workflow rules", "", "An internal working arrangement. By its own rule it is not restated in public documents"),
    ("Owner direction", "ROLES", "Organization and role instructions", "Charter", "Role duties and document formats; followed, not restated"),
    ("Owner direction", "RFC-000", "RFC lifecycle policy", "RFC 000", ""),

    ("SRC-A", "A1q", "Question: what tests can guarantee in place of formal proof", "", ""),
    ("SRC-A", "A1§1", "What tests can guarantee", "", ""),
    ("SRC-A", "A1§2", "Limits of testing", "Risk Register", ""),
    ("SRC-A", "A1§3", "Division of labor with formal verification", "", ""),
    ("SRC-A", "A1§4", "A test-design approach", "", ""),
    ("SRC-A", "A2q", "Request: several crate-splitting proposals", "", ""),
    ("SRC-A", "A2§1", "Proposal 1: search core, governance, external boundaries", "Architectural Proposals", ""),
    ("SRC-A", "A2§2", "Proposal 2: engine and a family of representations", "Architectural Proposals", ""),
    ("SRC-A", "A2§3", "Proposal 3: microkernel and adapters", "Architectural Proposals", ""),
    ("SRC-A", "A2§4", "Proposal 4: search and validation pipeline", "Architectural Proposals", ""),
    ("SRC-A", "A2§5", "Comparison of the four", "Architectural Proposals", "A comparison table; no requirement of its own"),
    ("SRC-A", "A2§6", "Guidelines for choosing", "Architectural Proposals", ""),
    ("SRC-A", "A3q", "Request: a careful threat model", "", ""),
    ("SRC-A", "A3§1", "Trust boundaries and components", "Threat Inventory", ""),
    ("SRC-A", "A3§2", "Threat categories", "Threat Inventory", ""),
    ("SRC-A", "A3§3", "Mitigations", "Threat Inventory", ""),
    ("SRC-A", "A3§4", "Priorities", "", ""),
    ("SRC-A", "A4q", "Question: quick start, easy installation, proof-of-concept use", "", ""),
    ("SRC-A", "A4§1", "Quick start", "", ""),
    ("SRC-A", "A4§2", "Installation", "", ""),
    ("SRC-A", "A4§3", "Proof-of-concept use", "", "The \"PoC mode\" itself; the owner objected to it in exchange 6"),
    ("SRC-A", "A4§4", "Summary", "", "A summary of the three sections before it"),
    ("SRC-A", "A5q", "Request: concrete commands, code and output format", "", ""),
    ("SRC-A", "A5§1", "CLI commands", "", "Command and option names; they are placeholders"),
    ("SRC-A", "A5§2", "Rust example", "", "Type and method names; they are placeholders"),
    ("SRC-A", "A5§3", "Output formats", "", "Field names and example values; they are illustrations"),
    ("SRC-A", "A5§4", "Keeping the output readable", "", ""),
    ("SRC-A", "A6q", "Statement: doubt about a PoC mode shipped with production", "", ""),
    ("SRC-A", "A6§1", "Risks of bundling", "Threat Inventory", ""),
    ("SRC-A", "A6§2", "Separation strategies", "", ""),
    ("SRC-A", "A6§3", "Comparison", "", "A comparison of the two approaches; no requirement of its own"),
    ("SRC-A", "A7q", "Question: how to separate experiments from governed execution", "", ""),
    ("SRC-A", "A7§1", "Crate split", "Architectural Proposals", ""),
    ("SRC-A", "A7§2", "Configuration and policy types", "", ""),
    ("SRC-A", "A7§3", "Cargo and features", "", ""),
    ("SRC-A", "A7§4", "Comparison", "", ""),
    ("SRC-A", "A7§5", "Startup order", "Architectural Proposals", ""),
    ("SRC-A", "A8q", "Statement: visualization matters for verifying results", "", ""),
    ("SRC-A", "A8§1", "What to visualize", "", ""),
    ("SRC-A", "A8§2", "Placement in the architecture", "Architectural Proposals", ""),
    ("SRC-A", "A8§3", "CLI, reports and GUI", "", ""),
    ("SRC-A", "A8§4", "Fit in the workspace", "Architectural Proposals", ""),
    ("SRC-A", "A9q", "Request: screens and flows for reviewers", "", ""),
    ("SRC-A", "A9§1", "Screen layout", "", ""),
    ("SRC-A", "A9§2", "Interaction flow", "", ""),
    ("SRC-A", "A9§3", "Practical points", "", ""),
    ("SRC-A", "A10q", "Request: handoff to existing systems, with the audit trail", "", ""),
    ("SRC-A", "A10§1", "Integration architecture", "", ""),
    ("SRC-A", "A10§2", "Audit trail and review notes", "", "Skipping validation \"if exceptionally permitted\"; excluded by the owner's direction"),
    ("SRC-A", "A10§3", "Handoff patterns", "", ""),
    ("SRC-A", "A10§4", "Safety points of the handoff", "Threat Inventory", ""),
    ("SRC-A", "A11q", "Request: rules for human edits and conditional adoption", "", ""),
    ("SRC-A", "A11§1", "Human modification", "Threat Inventory", ""),
    ("SRC-A", "A11§2", "Conditional adoption", "Threat Inventory", ""),
    ("SRC-A", "A11§3", "Handling matrix", "", ""),
    ("SRC-A", "A11§4", "Guard rules", "", ""),

    ("SRC-B", "B1", "Scope and objectives", "", "Restates the mission and SRC-A's goals"),
    ("SRC-B", "B2", "Requirements (its digest of SRC-A)", "", ""),
    ("SRC-B", "B3", "External reference standards", "", ""),
    ("SRC-B", "B4", "Architecture options and crate organization", "Architectural Proposals", "The `Individual` trait and the feature layout as written; see the source materials review, section 3"),
    ("SRC-B", "B5", "Data structures and workflow", "", "Joining a thread with a timeout; the method does not exist"),
    ("SRC-B", "B6", "Safety, sandbox and security", "Threat Inventory", ""),
    ("SRC-B", "B7", "Output, telemetry and reporting", "", ""),
    ("SRC-B", "B8", "User interfaces", "", "Command and type names; they are placeholders"),
    ("SRC-B", "B9", "Monitoring, logging and audit trail", "Threat Inventory", "Its reading of conditional adoption; SRC-A and the owner say otherwise"),
    ("SRC-B", "B10", "Testing strategy", "", ""),
    ("SRC-B", "B11", "Phased roadmap", "Architectural Proposals", ""),
    ("SRC-B", "B12", "Risks and open decisions", "Open Decisions", "The suggestion that a GUI is out of scope"),
    ("SRC-B", "B13", "Example commands", "", ""),
    ("SRC-B", "B14", "Conclusion", "", "No content of its own"),

    ("SRC-C", "C0", "Preamble", "", "A list of what it could not verify without the requirements: names, license, the order of tree and Cartesian GP, timelines for bindings"),
    ("SRC-C", "C1.1", "Positioning and scope", "Architectural Proposals", "Claims about other libraries; not checked"),
    ("SRC-C", "C1.2", "Crate topology", "Architectural Proposals", ""),
    ("SRC-C", "C1.3", "Toolchain and dependencies", "", ""),
    ("SRC-C", "C1.4", "Roadmap", "Architectural Proposals", "A crates.io dry run; publishing needs the owner's authorization"),
    ("SRC-C", "C1.5", "Risk register", "Risk Register", ""),
    ("SRC-C", "C2.1", "GA requirements", "", ""),
    ("SRC-C", "C2.2", "GP requirements", "", ""),
    ("SRC-C", "C2.3", "Lifecycle, termination, observability", "", ""),
    ("SRC-C", "C2.4", "Non-functional requirements", "", ""),
    ("SRC-C", "C2.5", "Benchmarks", "", ""),
    ("SRC-C", "C3.1", "Layers and dependency rules", "Architectural Proposals", ""),
    ("SRC-C", "C3.2", "Domain model and codec", "Architectural Proposals", ""),
    ("SRC-C", "C3.3", "Cross-cutting subsystems", "", ""),
    ("SRC-C", "C4.1", "Core traits, fitness, errors", "Architectural Proposals", ""),
    ("SRC-C", "C4.2", "GA design", "", ""),
    ("SRC-C", "C4.3", "Tree GP and typed GP design", "", ""),
    ("SRC-C", "C4.4", "Cartesian GP design", "", ""),
    ("SRC-C", "C4.5", "Serialization, checkpoints, cancellation", "", ""),
]
KEYSET = {k[1] for k in KEYS}

SRCC_IDS = (["FR-GA-%02d" % i for i in range(1, 9)] + ["FR-GP-%02d" % i for i in range(1, 8)]
            + ["NFR-PERF-01", "NFR-PERF-02", "NFR-PERF-03", "NFR-DET-01", "NFR-CONC-01", "NFR-PORT-01"]
            + ["RSK-%02d" % i for i in range(1, 6)])
SRCC_EXTRA = {
    "RSK-01": "Risk R-24. The requirements it could not see are SRC-A, which this project has",
    "RSK-02": "Risk R-14",
    "RSK-03": "Risk R-11. It matters in full only if D-06 makes `no_std` a goal",
    "RSK-04": "Risk R-01 for bloat. Premature convergence is a matter of search quality: TEL-01, GA-08, GA-10",
    "RSK-05": "Risk R-02",
    "NFR-CONC-01": "Its conditional `Send + Sync` bound is not adopted (ARC-08)",
}

VERIFY = collections.OrderedDict([
    ("PBT", "Property-based test"),
    ("DET", "Deterministic test: unit, scenario or golden file"),
    ("REG", "Regression test on a problem with a known result"),
    ("SMK", "Smoke test"),
    ("STR", "Stress test"),
    ("FUZ", "Fuzzing"),
    ("BEN", "Benchmark"),
    ("STA", "Static check: compiler, lints, dependency and feature checks"),
    ("INS", "Inspection: design or code review"),
    ("DOC", "Documentation review"),
    ("DEM", "Demonstration with recorded evidence"),
])
# The milestones of the implementation plan, in their phases.
PHASES = collections.OrderedDict([
    ("1. GA from Rust", ["M1", "M2"]),
    ("2. Experiments from the command line", ["M3"]),
    ("3. Tree GP and symbolic regression", ["M4", "M5", "M6"]),
    ("4. More GP representations", ["M7"]),
    ("5. Governed execution and review", ["M8", "M9", "M10", "M11"]),
    ("6. Isolated evaluation", ["M12"]),
    ("7. Viewer", ["M13"]),
])
MS_TITLES = collections.OrderedDict([
    ("M1", "Kernel"), ("M2", "Library"), ("M3", "Results and the experiment command"),
    ("M4", "Expression language"), ("M5", "Tree GP and symbolic regression"),
    ("M6", "Fitting from the command line"), ("M7", "Linear, grammar and graph GP"),
    ("M8", "Policy, gates and admission"), ("M9", "Jobs and records"),
    ("M10", "Reports without a display"), ("M11", "Review and handoff"), ("M12", "Isolated evaluation"),
    ("M13", "Interactive viewer"),
])
MILESTONES = [m + plus for m in MS_TITLES for plus in ("", "+")] + ["L", "—"]
STAGES = ["S2", "S3", "S4", "Later", "—"]

errors = []


def err(msg):
    errors.append(msg)


# ------------------------------------------------------------------ checks
ids = [q["id"] for q in REQS]
if len(ids) != len(set(ids)):
    err("duplicate requirement IDs: %s" % [i for i, c in collections.Counter(ids).items() if c > 1])
IDSET = set(ids)
titles = collections.Counter(q["title"] for q in REQS)
for t, c in titles.items():
    if c > 1:
        err("duplicate title: %s" % t)

last = {}
for q in REQS:
    m = re.fullmatch(r"([A-Z]+)-(\d\d)", q["id"])
    if not m or m.group(1) not in AREAS:
        err("bad id %s" % q["id"])
        continue
    area, n = m.group(1), int(m.group(2))
    if n != last.get(area, 0) + 1:
        err("%s out of sequence" % q["id"])
    last[area] = n
    q["area"] = area


# ------------------------------------------------------------------ ADRs
ADR_DIR = ROOT / "docs" / "src" / "adr"
ADRS = collections.OrderedDict()
REQ_ADRS = collections.defaultdict(list)
Q_ADRS = collections.defaultdict(list)
for f in sorted(ADR_DIR.glob("[0-9][0-9][0-9][0-9]-*.md")):
    text = f.read_text(encoding="utf-8")
    num = f.name[:4]
    m = re.match(r"# ADR-(\d{4}): (.+)\n", text)
    if not m or m.group(1) != num:
        err("%s: the first line is not '# ADR-%s: title'" % (f.name, num))
        continue

    def header(name, text=text):
        h = re.search(r"^- \*\*%s:\*\* (.*)$" % name, text, re.M)
        return h.group(1) if h else ""

    reqs = re.findall(r"\b[A-Z]{2,3}-\d\d\b", header("Requirements"))
    for i in reqs:
        if i not in IDSET:
            err("%s: its Requirements line names unknown %s" % (f.name, i))
        elif num not in [n for n, _ in REQ_ADRS[i]]:
            REQ_ADRS[i].append((num, f.name))
    for q in re.findall(r"\bQ-\d\d\b", header("Answers")):
        Q_ADRS[q].append((num, f.name))
    ADRS[num] = dict(file=f.name, title=m.group(2), status=header("Status"), requirements=reqs,
                     owner=header("Decision owner").split(".")[0].strip())


def adr_links(pairs):
    return ", ".join("[%s](../adr/%s)" % p for p in pairs) or "—"


def ref_ok(ref):
    if ref in IDSET:
        return True
    m = re.fullmatch(r"([DQ])-(\d\d)", ref)
    if not m:
        return False
    return 1 <= int(m.group(2)) <= (N_D if m.group(1) == "D" else N_Q)


def base_key(s):
    s = s.lstrip("~")
    return s.split(":")[0]


for q in REQS:
    i = q["id"]
    st = q["status"].split(":")
    if st[0] not in ("Binding", "Keep", "Change", "Decide", "Backlog", "Decline", "Add"):
        err("%s: bad status %s" % (i, q["status"]))
    if st[0] in ("Change", "Decide"):
        if len(st) != 2 or not ref_ok(st[1]):
            err("%s: status needs a valid reference" % i)
        if st[0] == "Decide" and st[1] not in q["decisions"]:
            err("%s: Decide reference missing from decisions column" % i)
    elif len(st) != 1:
        err("%s: unexpected status reference" % i)
    for d in q["decisions"]:
        if not re.fullmatch(r"[DQ]-\d\d", d) or not ref_ok(d):
            err("%s: bad decision %s" % (i, d))
    if q["decisions"] != sorted(q["decisions"]):
        err("%s: decisions not sorted" % i)
    if q["milestone"] not in MILESTONES:
        err("%s: bad milestone %s" % (i, q["milestone"]))
    if q["stage"] not in STAGES:
        err("%s: bad stage %s" % (i, q["stage"]))
    for v in q["verify"]:
        if v not in VERIFY:
            err("%s: bad verify %s" % (i, v))
    origin = [o.strip() for o in q["origin"].split(",")]
    for o in origin:
        if o not in ("Owner", "A", "B", "C", "Architect"):
            err("%s: bad origin %s" % (i, o))
    if origin != sorted(origin, key=["Owner", "A", "B", "C", "Architect"].index):
        err("%s: origin order" % i)
    if not q["sources"]:
        err("%s: no sources" % i)
    letters = set()
    owner_src = False
    derived = False
    for s in q["sources"]:
        if s == "—":
            continue
        if re.fullmatch(r"S0§\d", s):
            continue
        if s.startswith("~"):
            derived = True
        k = base_key(s)
        if k not in KEYSET:
            err("%s: unknown source key %s" % (i, s))
            continue
        if ":" in s and s.split(":")[1] not in SRCC_IDS:
            err("%s: unknown SRC-C id in %s" % (i, s))
        if s.startswith("~"):
            continue
        if re.fullmatch(r"A\d+q", k) or k[0] in "TR":
            owner_src = True
        else:
            letters.add(k[0])
    if "Architect" in origin:
        if origin != ["Architect"] or st[0] not in ("Add", "Decide"):
            err("%s: Architect origin must be alone, and status Add or Decide" % i)
        if letters or owner_src:
            err("%s: Architect origin cites a source without '~'" % i)
    else:
        if st[0] == "Add":
            err("%s: Add needs Architect origin" % i)
        if ("Owner" in origin) != owner_src:
            err("%s: Owner origin and owner sources disagree" % i)
        if set(o for o in origin if o != "Owner") != letters:
            err("%s: origin letters %s differ from source letters %s" % (i, origin, sorted(letters)))
        if derived:
            err("%s: '~' source on a non-Architect row" % i)
    if st[0] == "Binding" and "Owner" not in origin:
        err("%s: Binding without Owner origin" % i)
    if st[0] in ("Change", "Decline") and not q["note"]:
        err("%s: %s needs a note" % (i, st[0]))
    for field in ("title", "text"):
        if "|" in q[field]:
            err("%s: pipe in %s" % (i, field))
    if q["note"]:
        for ref in re.findall(r"\b(?:[A-Z]{2,3}-\d\d)\b", q["note"]):
            if ref.split("-")[0] in AREAS and ref not in IDSET:
                err("%s: note cites unknown %s" % (i, ref))
    for ref in re.findall(r"\b(?:[A-Z]{2,3}-\d\d)\b", q["text"]):
        if ref.split("-")[0] in AREAS and ref not in IDSET:
            err("%s: text cites unknown %s" % (i, ref))


# ------------------------------------------------------------------ rendering
def origin_class(q):
    if q["origin"] == "Architect":
        return "Architect"
    if "Owner" in q["origin"]:
        return "Owner"
    return "Proposal"


def status_cell(q):
    st = q["status"].split(":")
    return st[0] if len(st) == 1 else "%s (%s)" % (st[0], st[1])


def sources_cell(q):
    out = []
    for s in q["sources"]:
        if s == "—":
            out.append("—")
        elif s.startswith("S0§"):
            out.append("S0 §" + s[3:])
        elif s.startswith("~"):
            out.append("from " + s[1:])
        elif ":" in s:
            k, sub = s.split(":")
            if out and out[-1].startswith(k + " (") and out[-1].endswith(")"):
                out[-1] = out[-1][:-1] + ", " + sub + ")"
            else:
                out.append("%s (%s)" % (k, sub))
        else:
            out.append(s)
    return ", ".join(out)


def area_block(area):
    rows = [q for q in REQS if q["area"] == area]
    out = ["### %s: %s" % (area, AREAS[area]), ""]
    if area in AREA_INTRO:
        out += [AREA_INTRO[area], ""]
    out += ["| ID | Requirement | Origin | Status |", "|---|---|---|---|"]
    for q in rows:
        out.append("| %s | **%s.** %s | %s | %s |" % (q["id"], q["title"], q["text"], q["origin"], status_cell(q)))
    notes = [q for q in rows if q["note"]]
    if notes:
        out += ["", "Notes:", ""]
        for q in notes:
            out.append("- **%s.** %s" % (q["id"], q["note"]))
    out.append("")
    return "\n".join(out)


def catalog():
    out = []
    for n, (gtitle, areas) in enumerate(GROUPS, start=1):
        out += ["## %s" % gtitle, ""]
        for a in areas:
            out.append(area_block(a))
    return "\n".join(out).rstrip() + "\n"


STATUSES = ["Binding", "Keep", "Add", "Change", "Decide", "Backlog", "Decline"]
CLASSES = ["Owner", "Proposal", "Architect"]


def counts_table():
    c = collections.Counter((q["status"].split(":")[0], origin_class(q)) for q in REQS)
    out = ["| Status | Owner | Proposal | Architect | Total |", "|---|---:|---:|---:|---:|"]
    for s in STATUSES:
        row = [c.get((s, k), 0) for k in CLASSES]
        out.append("| %s | %s | %d |" % (s, " | ".join(str(x) if x else "–" for x in row), sum(row)))
    tot = [sum(c.get((s, k), 0) for s in STATUSES) for k in CLASSES]
    out.append("| **Total** | %s | **%d** |" % (" | ".join("**%d**" % x for x in tot), sum(tot)))
    return "\n".join(out)


def rtm():
    out = []
    for area in AREAS:
        rows = [q for q in REQS if q["area"] == area]
        out += ["### %s: %s" % (area, AREAS[area]), "",
                "| ID | Requirement | Sources | Design | ADR | Decisions | Milestone | Verify | Tests |",
                "|---|---|---|---|---|---|---|---|---|"]
        for q in rows:
            out.append("| %s | %s | %s | %s | %s | %s | %s | %s | %s |" % (
                q["id"], q["title"], sources_cell(q), q["stage"], adr_links(REQ_ADRS.get(q["id"], [])),
                ", ".join(q["decisions"]) or "—", q["milestone"], ", ".join(q["verify"]) or "—",
                len(TESTS_BY_NAME[q["id"]]) if q["id"] in TESTS_BY_NAME else "—"))
        out.append("")
    return "\n".join(out).rstrip() + "\n"


def backward():
    cited = collections.defaultdict(list)
    for q in REQS:
        for s in q["sources"]:
            if s == "—" or s.startswith("S0§"):
                continue
            k = base_key(s)
            if q["id"] not in cited[k]:
                cited[k].append(q["id"])
    out = []
    group = None
    for g, key, title, also, left in KEYS:
        if g != group:
            if group is not None:
                out.append("")
            out += ["### %s" % g, "",
                    "| Key | Section | Requirements | Also in | Not carried |", "|---|---|---|---|---|"]
            group = g
        reqs = cited.get(key, [])
        if not reqs and not also and not left:
            err("backward: key %s has no requirement and no explanation" % key)
        out.append("| %s | %s | %s | %s | %s |" % (key, title, ", ".join(reqs) or "—", also or "—", left or "—"))
    return "\n".join(out) + "\n"


def srcc():
    cited = collections.defaultdict(list)
    for q in REQS:
        for s in q["sources"]:
            if ":" in s:
                cited[s.split(":")[1]].append(q)
    out = ["| SRC-C identifier | gefe requirement | Status there | Remark |", "|---|---|---|---|"]
    for sid in SRCC_IDS:
        qs = cited.get(sid, [])
        if not qs and sid not in SRCC_EXTRA:
            err("SRC-C id %s is not mapped" % sid)
        out.append("| %s | %s | %s | %s |" % (
            sid, ", ".join(q["id"] for q in qs) or "—",
            ", ".join(sorted({status_cell(q) for q in qs})) or "—", SRCC_EXTRA.get(sid, "—")))
    return "\n".join(out)


def milestone_load():
    base = collections.Counter()
    other = collections.Counter()
    for q in REQS:
        b = q["milestone"].rstrip("+")
        if q["status"].split(":")[0] in ("Binding", "Keep", "Add"):
            base[b] += 1
        else:
            other[b] += 1
    out = ["| Phase | Milestone | Baseline rows (Binding, Keep, Add) | Other rows |", "|---|---|---:|---:|"]
    for phase, ms in PHASES.items():
        for n, m in enumerate(ms):
            out.append("| %s | %s %s | %d | %d |" % (phase if n == 0 else "", m, MS_TITLES[m], base[m], other[m]))
    out.append("| | Later | %d | %d |" % (base["L"], other["L"]))
    out.append("| | Not tied to a milestone | %d | %d |" % (base["—"], other["—"]))
    out.append("| | **Total** | **%d** | **%d** |" % (sum(base.values()), sum(other.values())))
    return "\n".join(out)


def decisions_reverse():
    rev = collections.defaultdict(list)
    for q in REQS:
        for d in q["decisions"]:
            rev[d].append(q["id"])
    order = ["D-%02d" % i for i in range(1, N_D + 1)] + ["Q-%02d" % i for i in range(1, N_Q + 1)]
    out = ["| Decision | State | Rows | Requirements that depend on it |", "|---|---|---:|---|"]
    for d in order:
        if d.startswith("D-"):
            state = "Decided %s" % DECIDED[d] if d in DECIDED else "Open"
        elif Q_ADRS.get(d):
            # An answer in a record that is still proposed is marked as such.
            proposed = all(ADRS[n]["status"].startswith("Proposed") for n, _ in Q_ADRS[d])
            state = ("Answered in a proposed record: " if proposed else "Answered: ") + adr_links(Q_ADRS[d])
        else:
            state = "Open (%s)" % Q_STAGE[d]
        out.append("| %s | %s | %d | %s |" % (d, state, len(rev.get(d, [])), ", ".join(rev.get(d, [])) or "—"))
    return "\n".join(out)


def verify_legend():
    out = ["| Code | Verified by |", "|---|---|"]
    for k, v in VERIFY.items():
        out.append("| %s | %s |" % (k, v))
    return "\n".join(out)


# ------------------------------------------------------------------ tests
def known_names():
    """Every name that a trace line may use, by kind."""
    design = ROOT / "docs" / "src" / "design"
    threats = sorted(set(re.findall(r"^\| (TH-\d\d) \| ", (design / "threat-model.md").read_text(encoding="utf-8"), re.M)))
    core = (design / "core-model.md").read_text(encoding="utf-8")
    at = core.find("\n## Invariants\n")
    numbers = []
    if at < 0:
        err("core-model.md: the section 'Invariants' was not found")
    else:
        end = core.find("\n## ", at + 1)
        numbers = [int(n) for n in re.findall(r"^(\d+)\. \*\*", core[at:end if end > 0 else len(core)], re.M)]
        if not numbers or numbers != list(range(1, len(numbers) + 1)):
            err("core-model.md: the invariants are not numbered 1, 2, 3, ...: %s" % numbers)
    limits = []
    for folder in ("proposed", "accepted", "done"):
        for f in sorted((ROOT / "rfcs" / folder).glob("[0-9][0-9][0-9]-*.md")):
            for name in re.findall(r"^\| [^|]+ \| `(LIM-[a-z0-9-]+)` \| ", f.read_text(encoding="utf-8"), re.M):
                if name in limits:
                    err("%s: the limit %s has its trace name twice" % (f.name, name))
                limits.append(name)
    return collections.OrderedDict([
        ("requirements", [q["id"] for q in REQS]),
        ("threats", threats),
        ("invariants", ["INV-%02d" % n for n in numbers]),
        ("limits", limits),
    ])


KNOWN = known_names()
TRACED = trace_lines.read(ROOT, set(n for names in KNOWN.values() for n in names))
for e in TRACED.errors:
    err("trace line: " + e)
TESTS_BY_NAME = TRACED.by_name()


def tests_cell(tests):
    by_file = collections.OrderedDict()
    for t in tests:
        by_file.setdefault(t.file, []).append(t.name)
    return "; ".join("`%s`: %s" % (f, ", ".join("`%s`" % n for n in names)) for f, names in by_file.items())


def tests_table(kind):
    rows = [(n, TESTS_BY_NAME[n]) for n in KNOWN[kind] if n in TESTS_BY_NAME]
    if not rows:
        return "None yet."
    out = ["| Name | Tests | Where |", "|---|---|---|"]
    out += ["| %s | %d | %s |" % (n if kind in ("requirements", "threats") else "`%s`" % n, len(t), tests_cell(t))
            for n, t in rows]
    return "\n".join(out)


def tests_counts():
    if not TRACED.by_test:
        return "**No test exists yet.** The first tests come with the first milestone."
    out = ["| | Count |", "|---|---|",
           "| Tests that a trace line names | %d |" % len(TRACED.by_test),
           "| Trace lines | %d |" % TRACED.lines,
           "| Source files read | %d |" % TRACED.files]
    for kind in KNOWN:
        out.append("| Of %d %s, named by a test | %d |" % (
            len(KNOWN[kind]), kind, sum(1 for n in KNOWN[kind] if n in TESTS_BY_NAME)))
    return "\n".join(out)


def fill(tpl_name, out_name, mapping):
    text = (HERE / "templates" / tpl_name).read_text(encoding="utf-8")
    for k, v in mapping.items():
        if "<<%s>>" % k not in text:
            err("%s: placeholder %s not found" % (tpl_name, k))
        text = text.replace("<<%s>>" % k, v)
    left = re.findall(r"<<[A-Z_]+>>", text)
    if left:
        err("%s: unfilled placeholders %s" % (tpl_name, left))
    (OUT / out_name).write_text(text, encoding="utf-8")


total = len(REQS)
by_class = collections.Counter(origin_class(q) for q in REQS)
by_status = collections.Counter(q["status"].split(":")[0] for q in REQS)
baseline = by_status["Binding"] + by_status["Keep"] + by_status["Add"]

fill("requirements.md", "requirements.md", {
    "COUNTS": counts_table(),
    "CATALOG": catalog(),
    "TOTAL": str(total),
    "BASELINE": str(baseline),
})
fill("traced-tests.md", "traced-tests.md", {
    "NINV": "%02d" % len(KNOWN["invariants"]),
    "COUNTS": tests_counts(),
    "REQUIREMENTS": tests_table("requirements"),
    "THREATS": tests_table("threats"),
    "INVARIANTS": tests_table("invariants"),
    "LIMITS": tests_table("limits"),
})
fill("traceability.md", "traceability.md", {
    "VERIFY": verify_legend(),
    "RTM": rtm(),
    "BACKWARD": backward(),
    "SRCC": srcc(),
    "MSLOAD": milestone_load(),
    "DECISIONS": decisions_reverse(),
    "TOTAL": str(total),
})


def rewrite_adr_lists():
    """The index table of the ADR log, and the ADR entries of the book's summary."""
    index = ADR_DIR / "README.md"
    text = index.read_text(encoding="utf-8")
    head = "| ADR | Title | Status | Decision owner |\n|---|---|---|---|\n"
    if text.count(head) != 1:
        err("adr/README.md: the index table was not found")
        return
    rows = "".join("| [%s](%s) | %s | %s | %s |\n" % (n, a["file"], a["title"], a["status"], a["owner"])
                   for n, a in ADRS.items())
    index.write_text(text[:text.index(head)] + head + rows, encoding="utf-8")

    summary = ROOT / "docs" / "src" / "SUMMARY.md"
    lines = summary.read_text(encoding="utf-8").split("\n")
    parent = "- [Architecture Decision Records](adr/README.md)"
    if lines.count(parent) != 1:
        err("SUMMARY.md: the ADR entry was not found")
        return
    at = lines.index(parent) + 1
    end = at
    while end < len(lines) and lines[end].startswith("  - [ADR-"):
        end += 1
    lines[at:end] = ["  - [ADR-%s: %s](adr/%s)" % (n, a["title"], a["file"]) for n, a in ADRS.items()]
    summary.write_text("\n".join(lines), encoding="utf-8")


rewrite_adr_lists()

if errors:
    print("ERRORS:")
    for e in errors:
        print("  -", e)
    sys.exit(1)

print("requirements: %d" % total)
print("by origin class:", dict(by_class))
print("by status:", {s: by_status[s] for s in STATUSES})
print("baseline (Binding+Keep+Add): %d" % baseline)
print("by area:", {a: sum(1 for q in REQS if q["area"] == a) for a in AREAS})

print("source keys:", len(KEYS))
print("trace lines: %d in %d source files; tests named: %d; names known: %s" % (
    TRACED.lines, TRACED.files, len(TRACED.by_test), {k: len(v) for k, v in KNOWN.items()}))
print("ADRs read: %d; requirements named by an ADR: %d; questions answered: %d" % (
    len(ADRS), sum(1 for i in IDSET if REQ_ADRS.get(i)), sum(1 for q in Q_ADRS if Q_ADRS[q])))
