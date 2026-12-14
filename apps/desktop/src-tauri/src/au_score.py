#!/usr/bin/env python3
"""Offline aggregate scores for an Australian software shortlist.

Reads only four files inside DIRECTORY. Prints aggregates. Does not print
raw postings, names, urls, or locations.

  python3 au_score.py DIRECTORY [--json]

Exit 0 when DIRECTORY is readable. Exit 2 when the directory or shortlist
cannot be read. Missing resume, LinkedIn, or GitHub evidence is null, not 0.
An explicitly listed missing skill with no grade scores 0. An ungraded
matched skill scores 0.4. A resume grade overrides that shortlist label.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

GRADE = {"proven": 1.0, "applied": 0.7, "none": 0.0}

# Explicit Australian places. Ambiguous tokens (WA, SA, VIC, NT, bare Victoria)
# are not in this list.
_AU_RE = re.compile(
    r"\b("
    r"australia|australian|aus|"
    r"sydney|melbourne|brisbane|perth|adelaide|canberra|hobart|darwin|"
    r"gold coast|newcastle|wollongong|geelong|cairns|townsville|"
    r"sunshine coast|toowoomba|ballarat|bendigo|launceston|"
    r"new south wales|queensland|south australia|western australia|"
    r"tasmania|northern territory|australian capital territory|"
    r"nsw|qld|tas|act"
    r")\b",
    re.I,
)
_OVERSEAS_RE = re.compile(
    r"\b("
    r"united states|u\.s\.a\.|u\.s\.|usa|amer|emea|"
    r"united kingdom|u\.k\.|uk|britain|england|scotland|wales|"
    r"london|manchester|edinburgh|glasgow|"
    r"new york|nyc|san francisco|seattle|austin|boston|chicago|"
    r"los angeles|denver|atlanta|dallas|houston|miami|"
    r"washington|california|texas|colorado|silicon valley|bay area|"
    r"canada|toronto|vancouver|victoria,?\s+bc|british columbia|"
    r"mexico|poland|"
    r"new zealand|auckland|wellington|"
    r"singapore|india|bangalore|bengaluru|china|japan|tokyo|"
    r"germany|berlin|ireland|dublin|france|paris|"
    r"south africa|netherlands|amsterdam"
    r")\b",
    re.I,
)
_US_TOKEN = re.compile(r"\bus\b", re.I)
_NSW_PHRASE = re.compile(r"new south wales", re.I)
# Strict name allowlist. Lane, Open to Work, location, counts, and activity stay out.
_LINKEDIN_CHECKS = frozenset({
    "headline is filled in",
    "headline names your target role",
    "featured has links",
    "about points to your portfolio",
})
_GITHUB_CHECKS = frozenset({
    "bio set",
    "website links your portfolio",
    "profile readme",
    "pinned repos given",
    "readme explains it",
    "readme shows decisions",
    "live demo link",
    "description",
    "tests in the repo",
    "ci workflow",
    "license",
    "topics",
    "your own work, not a fork",
})
_CHECK_ALLOW = {
    "linkedin-score.json": _LINKEDIN_CHECKS,
    "github-score.json": _GITHUB_CHECKS,
}
_KEYWORD_ONLY = 0.4

LIMITATIONS = [
    "Scores describe this local file only. They are not a hire prediction.",
    "No external occupation taxonomy, BLS, calibration bump, or previously saved score is used.",
    "Location uses the raw location string. location_label is ignored.",
    "Remote, APAC, ANZ, and global are uncertain. They are not treated as Australian.",
    "A missing evidence file stays null. An ungraded matched skill scores 0.4. An explicitly listed missing skill with no grade scores 0. A resume grade overrides the shortlist label.",
    "LinkedIn and GitHub use an unweighted mean of an explicit check allowlist. Activity, badges, Open to Work, location, counts, lanes, and personal attributes are left out.",
    "This tool does not claim compliance with any employment or privacy law.",
]


def _load(path: Path):
    return json.loads(path.read_text(encoding="utf-8"))


def classify_location(raw: str) -> str:
    """Return 'au', 'excluded', or 'uncertain' from the raw location only."""
    text = " ".join(str(raw or "").split())
    if not text:
        return "uncertain"
    # Drop the NSW phrase before the overseas scan so "Wales" is not read as the UK.
    overseas_text = _NSW_PHRASE.sub(" ", text)
    au = bool(_AU_RE.search(text))
    overseas = bool(_OVERSEAS_RE.search(overseas_text) or _US_TOKEN.search(overseas_text))
    if overseas and au:
        return "uncertain"
    if overseas:
        return "excluded"
    if au:
        return "au"
    return "uncertain"


def _norm(value: str) -> str:
    return " ".join(str(value or "").split()).casefold().rstrip("/")


def _dedup_key(job: dict) -> tuple:
    url = _norm(job.get("url"))
    if url:
        return ("url", url)
    return ("posting", _norm(job.get("company")), _norm(job.get("title")))


def partition_jobs(jobs: list) -> dict:
    buckets = {"au": [], "uncertain": [], "excluded": []}
    seen = set()
    for job in jobs:
        if not isinstance(job, dict):
            continue
        key = _dedup_key(job)
        if key in seen:
            continue
        seen.add(key)
        buckets[classify_location(job.get("location"))].append(job)
    return buckets


def _grade_map(resume: dict) -> dict[str, str] | None:
    skills = resume.get("skills")
    if not isinstance(skills, list):
        return None
    out = {}
    for row in skills:
        if not isinstance(row, dict):
            continue
        name = str(row.get("skill") or "").strip().casefold()
        grade = str(row.get("grade") or "").strip().casefold()
        if name and grade in GRADE:
            out[name] = grade
    return out


def _skill_set(value) -> set[str]:
    if not isinstance(value, list):
        return set()
    return {str(item).strip().casefold() for item in value if str(item).strip()}


def _parse_quality(resume: dict) -> float | None:
    gate = resume.get("parse_gate")
    if not isinstance(gate, list) or not gate:
        return None
    flags = []
    for row in gate:
        if isinstance(row, dict) and isinstance(row.get("ok"), bool):
            flags.append(row["ok"])
    if not flags:
        return None
    return sum(flags) / len(flags)


def score_resume(au_jobs: list, resume: dict | None) -> dict:
    if resume is None:
        return {"score": None, "reason": "resume-score.json missing"}
    grades = _grade_map(resume)
    parse_q = _parse_quality(resume)
    if grades is None:
        return {"score": None, "reason": "resume skills missing"}
    if parse_q is None:
        return {"score": None, "reason": "parse_gate missing"}
    if not au_jobs:
        return {
            "score": None,
            "reason": "no explicit Australian jobs",
            "parse_quality": round(parse_q, 4),
            "jobs_scored": 0,
        }
    job_means = []
    known = unknown = fallback = conflict = 0
    for job in au_jobs:
        matched = _skill_set(job.get("matched"))
        missing = _skill_set(job.get("missing"))
        values = []
        for token in matched | missing:
            grade = grades.get(token)
            in_matched = token in matched
            in_missing = token in missing
            if grade is not None:
                known += 1
                values.append(GRADE[grade])
                # Grade replaces the shortlist label. Count a conflict when they disagree.
                label_gap = in_missing and not in_matched
                label_hit = in_matched and not in_missing
                if (in_matched and in_missing) or (label_hit and grade == "none") or (label_gap and grade != "none"):
                    conflict += 1
                continue
            unknown += 1
            if in_missing:
                values.append(0.0)
                if in_matched:
                    conflict += 1
            else:
                values.append(_KEYWORD_ONLY)
                fallback += 1
        if values:
            job_means.append(sum(values) / len(values))
    counts = {
        "skills_known": known,
        "skills_unknown": unknown,
        "fallback_count": fallback,
        "conflict_count": conflict,
    }
    if not job_means:
        return {
            "score": None,
            "reason": "no skills listed on Australian jobs",
            "parse_quality": round(parse_q, 4),
            "jobs_scored": 0,
            **counts,
        }
    evidence = sum(job_means) / len(job_means)
    score = round(100 * evidence * parse_q, 1)
    return {
        "score": score,
        "evidence": round(evidence, 4),
        "parse_quality": round(parse_q, 4),
        "jobs_scored": len(job_means),
        "jobs_without_graded_skills": len(au_jobs) - len(job_means),
        **counts,
        "formula": "100 * mean(per-job mean of proven=1, applied=0.7, none=0; ungraded matched=0.4; ungraded missing=0) * parse_gate pass rate",
    }


def _usable_checks(doc: dict, allow: frozenset[str]) -> tuple[list[bool], int]:
    checks = doc.get("checks")
    if not isinstance(checks, list):
        return [], 0
    used = []
    skipped = 0
    for row in checks:
        if not isinstance(row, dict):
            skipped += 1
            continue
        name = " ".join(str(row.get("check") or "").split()).casefold()
        if name not in allow or not isinstance(row.get("pass"), bool):
            skipped += 1
            continue
        used.append(row["pass"])
    return used, skipped


def score_checks(doc: dict | None, label: str) -> dict:
    if doc is None:
        return {"score": None, "reason": f"{label} missing"}
    used, skipped = _usable_checks(doc, _CHECK_ALLOW[label])
    if not used:
        return {
            "score": None,
            "reason": "no usable named checks",
            "checks_used": 0,
            "checks_skipped": skipped,
        }
    score = round(100 * sum(used) / len(used), 1)
    return {
        "score": score,
        "checks_used": len(used),
        "checks_passed": sum(used),
        "checks_skipped": skipped,
        "formula": "100 * unweighted mean of allowlisted checks with a boolean pass",
    }


def _optional(folder: Path, name: str):
    path = folder / name
    if not path.is_file():
        return None
    return _load(path)


def score_directory(folder: Path) -> dict:
    shortlist_path = folder / "shortlist.json"
    if not shortlist_path.is_file():
        raise FileNotFoundError("shortlist.json")
    jobs = _load(shortlist_path)
    if not isinstance(jobs, list):
        raise ValueError("shortlist.json must be an array")
    buckets = partition_jobs(jobs)
    resume = score_resume(buckets["au"], _optional(folder, "resume-score.json"))
    linkedin = score_checks(_optional(folder, "linkedin-score.json"), "linkedin-score.json")
    github = score_checks(_optional(folder, "github-score.json"), "github-score.json")
    return {
        "resume": resume["score"],
        "linkedin": linkedin["score"],
        "github": github["score"],
        "au_count": len(buckets["au"]),
        "uncertain_count": len(buckets["uncertain"]),
        "excluded_count": len(buckets["excluded"]),
        "components": {
            "resume": {k: v for k, v in resume.items() if k != "score"},
            "linkedin": {k: v for k, v in linkedin.items() if k != "score"},
            "github": {k: v for k, v in github.items() if k != "score"},
            "sample_size": {
                "au_jobs": len(buckets["au"]),
                "uncertain_jobs": len(buckets["uncertain"]),
                "excluded_jobs": len(buckets["excluded"]),
                "deduped": True,
            },
            "limitations": LIMITATIONS,
        },
    }


def format_text(result: dict) -> str:
    def num(value):
        return "unknown" if value is None else str(value)

    lines = [
        f"resume {num(result['resume'])}",
        f"linkedin {num(result['linkedin'])}",
        f"github {num(result['github'])}",
        f"au_count {result['au_count']}",
        f"uncertain_count {result['uncertain_count']}",
        f"excluded_count {result['excluded_count']}",
        "fallback_count " + str(result["components"]["resume"].get("fallback_count", 0)),
        "conflict_count " + str(result["components"]["resume"].get("conflict_count", 0)),
        "limitations " + str(len(result["components"]["limitations"])),
    ]
    return "\n".join(lines)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Offline Australian software job scores")
    parser.add_argument("directory")
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args(argv)
    folder = Path(args.directory)
    if not folder.is_dir():
        print("cannot read directory", file=sys.stderr)
        return 2
    try:
        result = score_directory(folder)
    except (OSError, json.JSONDecodeError, ValueError, FileNotFoundError):
        print("cannot read shortlist", file=sys.stderr)
        return 2
    if args.json:
        print(json.dumps(result, ensure_ascii=False))
    else:
        print(format_text(result))
    return 0


if __name__ == "__main__":
    sys.exit(main())
