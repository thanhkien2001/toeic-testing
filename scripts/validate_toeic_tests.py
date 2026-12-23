#!/usr/bin/env python3
"""
Strict structural, semantic, listening-alignment, and cross-test deduplication validator
for Lexis TOEIC 200-question full tests.
"""

from __future__ import annotations

import json
import re
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent

VALID_ACCENTS = {"US", "UK", "AU", "CA"}
VALID_ROLES = {"M", "W", "M1", "M2", "W1", "W2"}
EXPECTED_PART_COUNTS = {1: 6, 2: 25, 3: 39, 4: 30, 5: 30, 6: 16, 7: 54}

# Must mirror scripts/generate_toeic_audio.py voice mapping constraints:
# Non-US accents currently have 1 Female + 1 Male Edge TTS voice.
SINGLE_VOICE_ACCENTS = {"UK", "AU", "CA"}


def normalize_text(s: str) -> str:
    s = s.lower()
    s = s.replace("’", "'").replace("“", '"').replace("”", '"').replace("—", " ").replace("–", " ")
    s = re.sub(r"[^a-z0-9'\s]", " ", s)
    return re.sub(r"\s+", " ", s).strip()


def parse_part1_lines(transcript: str) -> tuple[list[tuple[str, str]], list[str]]:
    errs: list[str] = []
    parsed: list[tuple[str, str]] = []
    for raw in transcript.strip().splitlines():
        line = raw.strip()
        if not line:
            continue
        m = re.match(r"^\(([A-D])\)\s+(.+)$", line)
        if not m:
            errs.append(f"Invalid Part 1 transcript line (must be '(A) ...'): {line!r}")
        else:
            parsed.append((m.group(1), m.group(2).strip()))
    labels = [x[0] for x in parsed]
    if labels != ["A", "B", "C", "D"]:
        errs.append(f"Part 1 transcript labels must be ['A','B','C','D'], got {labels}")
    return parsed, errs


def parse_part2_lines(transcript: str) -> tuple[list[tuple[str, str]], list[str]]:
    errs: list[str] = []
    parsed: list[tuple[str, str]] = []
    for raw in transcript.strip().splitlines():
        line = raw.strip()
        if not line:
            continue
        m_q = re.match(r"^Q:\s+(.+)$", line)
        if m_q:
            parsed.append(("Q", m_q.group(1).strip()))
            continue
        m_opt = re.match(r"^\(([A-C])\)\s+(.+)$", line)
        if m_opt:
            parsed.append((m_opt.group(1), m_opt.group(2).strip()))
            continue
        errs.append(f"Invalid Part 2 transcript line (must be 'Q: ...' or '(A)-(C) ...'): {line!r}")
    labels = [x[0] for x in parsed]
    if labels != ["Q", "A", "B", "C"]:
        errs.append(f"Part 2 transcript labels must be ['Q','A','B','C'], got {labels}")
    return parsed, errs


def parse_speaker_lines(transcript: str, part: int) -> tuple[list[tuple[str, str, str]], list[str]]:
    errs: list[str] = []
    parsed: list[tuple[str, str, str]] = []
    for raw in transcript.strip().splitlines():
        line = raw.strip()
        if not line:
            continue
        m = re.match(r"^([MW][12]?)\s*\(([A-Z]{2})\):\s+(.+)$", line)
        if not m:
            errs.append(f"Invalid Part {part} speaker line (expected 'W (US): ...'): {line!r}")
            continue
        role, accent, text = m.group(1), m.group(2), m.group(3).strip()
        if role not in VALID_ROLES:
            errs.append(f"Invalid speaker role {role!r}")
        if accent not in VALID_ACCENTS:
            errs.append(f"Invalid accent {accent!r}")
        if not text:
            errs.append("Empty speaker turn text")
        parsed.append((role, accent, text))
    return parsed, errs


def check_quote_alignment(question_text: str, transcript: str) -> str | None:
    """If a Part 3/4 question asks what a speaker means/implies by a quoted phrase, verify exact presence."""
    if not re.search(r"\b(imply|mean)\b", question_text, re.IGNORECASE):
        return None
    quotes = re.findall(r'"([^"]{6,})"', question_text)
    if not quotes:
        return None
    norm_tr = normalize_text(transcript)
    for q_phrase in quotes:
        norm_q = normalize_text(q_phrase)
        if norm_q and norm_q not in norm_tr:
            return f"Quoted phrase {q_phrase!r} not found verbatim in spoken transcript!"
    return None


def check_explanation_consistency(qnum: int, correct_opt: str, explanation: str) -> str | None:
    """Catch obvious mismatch where explanation explicitly says 'chọn (X)' or 'đáp án (X)' with wrong letter."""
    if not explanation or len(explanation.strip()) < 10:
        return f"Q{qnum}: Missing or too short Vietnamese explanation"
    # Look for explicit patterns like "chọn (C)", "đáp án (C)", "→ (C)"
    matches = re.findall(
        r"(?:chọn|đáp án|→|->)\s*(?:phương án\s*)?\(?([A-D])\)?(?:\s|[,.\":;]|$)",
        explanation,
        re.IGNORECASE,
    )
    if matches:
        # Take the final stated choice in the explanation
        stated = matches[-1].upper()
        if stated != correct_opt and correct_opt not in [m.upper() for m in matches]:
            return f"Q{qnum}: correct_option is {correct_opt} but explanation states {matches}"
    return None


def validate_single_test(path: Path, check_images: bool = True, check_audio: bool = False) -> tuple[list[str], list[str], dict]:
    errors: list[str] = []
    warnings: list[str] = []
    data = json.loads(path.read_text(encoding="utf-8"))

    for req_field in ("title", "slug", "category", "difficulty", "meta_title", "meta_description", "summary", "parts"):
        if not data.get(req_field):
            errors.append(f"Missing top-level field: {req_field}")

    if data.get("difficulty") not in ("easy", "standard", "hard"):
        errors.append(f"Invalid difficulty: {data.get('difficulty')}")

    if check_audio:
        f_audio = data.get("full_audio_url")
        if not f_audio or not (ROOT / "public" / f_audio.lstrip("/")).exists():
            errors.append(f"Missing full_audio_url file on disk: {f_audio}")

    parts_by_num = {}
    for p in data.get("parts", []):
        pnum = p.get("part")
        if pnum in parts_by_num:
            errors.append(f"Duplicate part block: {pnum}")
        parts_by_num[pnum] = p

    if sorted(parts_by_num.keys()) != [1, 2, 3, 4, 5, 6, 7]:
        errors.append(f"Parts must be [1..7], got {sorted(parts_by_num.keys())}")
        return errors, warnings, {}

    all_questions: list[dict] = []
    answer_sequence: list[tuple[int, str]] = []
    accents_seen: Counter[str] = Counter()

    # Part 1 (Q1-Q6)
    p1_qs = parts_by_num[1].get("questions", [])
    if [q["question_number"] for q in p1_qs] != list(range(1, 7)):
        errors.append(f"Part 1 must have questions 1..6, got {[q['question_number'] for q in p1_qs]}")
    for q in p1_qs:
        qn = q["question_number"]
        all_questions.append(q)
        if q.get("content") is not None:
            errors.append(f"Q{qn} (Part 1): content must be null")
        if sorted(q.get("options", {}).keys()) != ["A", "B", "C", "D"]:
            errors.append(f"Q{qn} (Part 1): options must have exact keys A,B,C,D")
        if q.get("correct_option") not in ("A", "B", "C", "D"):
            errors.append(f"Q{qn} (Part 1): invalid correct_option {q.get('correct_option')}")
        else:
            answer_sequence.append((qn, q["correct_option"]))
        img = q.get("image_url") or ""
        if not img:
            errors.append(f"Q{qn} (Part 1): missing image_url")
        elif check_images and img.startswith("/"):
            img_disk = ROOT / "public" / img.lstrip("/")
            if not img_disk.exists() or img_disk.stat().st_size < 1000:
                errors.append(f"Q{qn} (Part 1): local image missing or empty: {img_disk}")
        _, tr_errs = parse_part1_lines(q.get("transcript") or "")
        for e in tr_errs:
            errors.append(f"Q{qn}: {e}")
        exp_err = check_explanation_consistency(qn, q.get("correct_option", ""), q.get("explanation") or "")
        if exp_err:
            errors.append(exp_err)

    # Part 2 (Q7-Q31)
    p2_qs = parts_by_num[2].get("questions", [])
    if [q["question_number"] for q in p2_qs] != list(range(7, 32)):
        errors.append(f"Part 2 must have questions 7..31, got count={len(p2_qs)}")
    for q in p2_qs:
        qn = q["question_number"]
        all_questions.append(q)
        if q.get("content") is not None:
            errors.append(f"Q{qn} (Part 2): content must be null")
        if sorted(q.get("options", {}).keys()) != ["A", "B", "C"]:
            errors.append(f"Q{qn} (Part 2): options must have exact keys A,B,C (no D)")
        if q.get("correct_option") not in ("A", "B", "C"):
            errors.append(f"Q{qn} (Part 2): invalid correct_option {q.get('correct_option')}")
        else:
            answer_sequence.append((qn, q["correct_option"]))
        _, tr_errs = parse_part2_lines(q.get("transcript") or "")
        for e in tr_errs:
            errors.append(f"Q{qn}: {e}")
        exp_err = check_explanation_consistency(qn, q.get("correct_option", ""), q.get("explanation") or "")
        if exp_err:
            errors.append(exp_err)

    # Part 3 (Q32-Q70, 13 groups x 3)
    p3_groups = parts_by_num[3].get("groups", [])
    if len(p3_groups) != 13:
        errors.append(f"Part 3 must have 13 groups, got {len(p3_groups)}")
    p3_expected_q = 32
    p3_three_spk = 0
    p3_graphics = 0
    p3_quotes = 0
    for idx, g in enumerate(p3_groups, 1):
        if g.get("order_index") != idx:
            errors.append(f"Part 3 group {idx}: order_index must be {idx}, got {g.get('order_index')}")
        lines, tr_errs = parse_speaker_lines(g.get("transcript") or "", 3)
        for e in tr_errs:
            errors.append(f"Part 3 G{idx}: {e}")
        if len(lines) < 3:
            errors.append(f"Part 3 G{idx}: must have >= 3 turns, got {len(lines)}")
        elif len(lines) < 4:
            warnings.append(f"Part 3 G{idx}: only {len(lines)} turns (ETS usually 4-6)")
        speakers = {(r, a) for r, a, _ in lines}
        for _, a, _ in lines:
            accents_seen[a] += 1
        if len(speakers) < 2:
            errors.append(f"Part 3 G{idx}: must have >= 2 distinct speakers, got {speakers}")
        if g.get("speaker_count") != len(speakers):
            errors.append(f"Part 3 G{idx}: speaker_count={g.get('speaker_count')} != actual {len(speakers)} ({speakers})")
        if len(speakers) >= 3:
            p3_three_spk += 1
        # Ensure no voice collision for same-gender non-US accents (e.g. W1 (UK) + W2 (UK))
        gender_accent_counts = Counter((r[0], a) for r, a in speakers)
        for (gen, acc), cnt in gender_accent_counts.items():
            if acc in SINGLE_VOICE_ACCENTS and cnt > 1:
                errors.append(
                    f"Part 3 G{idx}: Voice collision! Two '{gen}' speakers both use accent '{acc}'. Give them different accents or use US!"
                )
        passages = g.get("passages") or []
        has_graphic = bool(g.get("has_graphic"))
        if has_graphic != (len(passages) > 0):
            errors.append(f"Part 3 G{idx}: has_graphic={has_graphic} mismatches passages count={len(passages)}")
        if has_graphic:
            p3_graphics += 1
        qs = g.get("questions", [])
        if [q["question_number"] for q in qs] != [p3_expected_q, p3_expected_q + 1, p3_expected_q + 2]:
            errors.append(f"Part 3 G{idx}: expected Q{p3_expected_q}..{p3_expected_q+2}, got {[q['question_number'] for q in qs]}")
        p3_expected_q += 3
        group_mentions_graphic = False
        for q in qs:
            qn = q["question_number"]
            all_questions.append(q)
            content = (q.get("content") or "").strip()
            if not content:
                errors.append(f"Q{qn} (Part 3): missing question content")
            if "graphic" in content.lower():
                group_mentions_graphic = True
                if not has_graphic:
                    errors.append(f"Q{qn} (Part 3): asks about graphic but group has_graphic=False!")
            q_err = check_quote_alignment(content, g.get("transcript") or "")
            if q_err:
                errors.append(f"Q{qn} (Part 3): {q_err}")
            elif re.search(r'"[^"]{6,}"', content) and re.search(r"\b(imply|mean)\b", content, re.I):
                p3_quotes += 1
            opts = q.get("options", {})
            if sorted(opts.keys()) != ["A", "B", "C", "D"] or any(not str(v).strip() for v in opts.values()):
                errors.append(f"Q{qn} (Part 3): invalid/empty options A-D")
            if len({normalize_text(str(v)) for v in opts.values()}) != 4:
                errors.append(f"Q{qn} (Part 3): duplicate option text detected")
            if q.get("correct_option") not in ("A", "B", "C", "D"):
                errors.append(f"Q{qn} (Part 3): invalid correct_option")
            else:
                answer_sequence.append((qn, q["correct_option"]))
            exp_err = check_explanation_consistency(qn, q.get("correct_option", ""), q.get("explanation") or "")
            if exp_err:
                errors.append(exp_err)
        if has_graphic and not group_mentions_graphic:
            errors.append(f"Part 3 G{idx}: has_graphic=True but no question mentions 'graphic'!")

    if p3_three_spk < 2:
        warnings.append(f"Part 3 has only {p3_three_spk} three-speaker groups (target >= 2)")
    if p3_graphics < 3:
        warnings.append(f"Part 3 has only {p3_graphics} graphic groups (target >= 3)")

    # Part 4 (Q71-Q100, 10 groups x 3)
    p4_groups = parts_by_num[4].get("groups", [])
    if len(p4_groups) != 10:
        errors.append(f"Part 4 must have 10 groups, got {len(p4_groups)}")
    p4_expected_q = 71
    p4_graphics = 0
    for idx, g in enumerate(p4_groups, 1):
        if g.get("order_index") != idx:
            errors.append(f"Part 4 group {idx}: order_index must be {idx}")
        lines, tr_errs = parse_speaker_lines(g.get("transcript") or "", 4)
        for e in tr_errs:
            errors.append(f"Part 4 G{idx}: {e}")
        speakers = {(r, a) for r, a, _ in lines}
        for _, a, _ in lines:
            accents_seen[a] += 1
        if len(speakers) != 1:
            errors.append(f"Part 4 G{idx}: must have exactly 1 speaker, got {speakers}")
        if g.get("speaker_count") != 1:
            errors.append(f"Part 4 G{idx}: speaker_count must be 1")
        passages = g.get("passages") or []
        has_graphic = bool(g.get("has_graphic"))
        if has_graphic != (len(passages) > 0):
            errors.append(f"Part 4 G{idx}: has_graphic={has_graphic} mismatches passages count={len(passages)}")
        if has_graphic:
            p4_graphics += 1
        qs = g.get("questions", [])
        if [q["question_number"] for q in qs] != [p4_expected_q, p4_expected_q + 1, p4_expected_q + 2]:
            errors.append(f"Part 4 G{idx}: expected Q{p4_expected_q}..{p4_expected_q+2}")
        p4_expected_q += 3
        group_mentions_graphic = False
        for q in qs:
            qn = q["question_number"]
            all_questions.append(q)
            content = (q.get("content") or "").strip()
            if not content:
                errors.append(f"Q{qn} (Part 4): missing question content")
            if "graphic" in content.lower():
                group_mentions_graphic = True
                if not has_graphic:
                    errors.append(f"Q{qn} (Part 4): asks about graphic but group has_graphic=False!")
            q_err = check_quote_alignment(content, g.get("transcript") or "")
            if q_err:
                errors.append(f"Q{qn} (Part 4): {q_err}")
            opts = q.get("options", {})
            if sorted(opts.keys()) != ["A", "B", "C", "D"] or any(not str(v).strip() for v in opts.values()):
                errors.append(f"Q{qn} (Part 4): invalid/empty options A-D")
            if len({normalize_text(str(v)) for v in opts.values()}) != 4:
                errors.append(f"Q{qn} (Part 4): duplicate option text detected")
            if q.get("correct_option") not in ("A", "B", "C", "D"):
                errors.append(f"Q{qn} (Part 4): invalid correct_option")
            else:
                answer_sequence.append((qn, q["correct_option"]))
            exp_err = check_explanation_consistency(qn, q.get("correct_option", ""), q.get("explanation") or "")
            if exp_err:
                errors.append(exp_err)
        if has_graphic and not group_mentions_graphic:
            errors.append(f"Part 4 G{idx}: has_graphic=True but no question mentions 'graphic'!")

    if set(accents_seen.keys()) != VALID_ACCENTS:
        errors.append(f"Listening Parts 3-4 must use all 4 accents {VALID_ACCENTS}, saw {dict(accents_seen)}")

    # Part 5 (Q101-Q130)
    p5_qs = parts_by_num[5].get("questions", [])
    if [q["question_number"] for q in p5_qs] != list(range(101, 131)):
        errors.append(f"Part 5 must have questions 101..130, got count={len(p5_qs)}")
    for q in p5_qs:
        qn = q["question_number"]
        all_questions.append(q)
        content = (q.get("content") or "").strip()
        if "___" not in content:
            errors.append(f"Q{qn} (Part 5): missing blank '___' in sentence")
        opts = q.get("options", {})
        if sorted(opts.keys()) != ["A", "B", "C", "D"] or any(not str(v).strip() for v in opts.values()):
            errors.append(f"Q{qn} (Part 5): invalid/empty options A-D")
        if len({normalize_text(str(v)) for v in opts.values()}) != 4:
            errors.append(f"Q{qn} (Part 5): duplicate option text detected")
        if q.get("correct_option") not in ("A", "B", "C", "D"):
            errors.append(f"Q{qn} (Part 5): invalid correct_option")
        else:
            answer_sequence.append((qn, q["correct_option"]))
        exp_err = check_explanation_consistency(qn, q.get("correct_option", ""), q.get("explanation") or "")
        if exp_err:
            errors.append(exp_err)

    # Part 6 (Q131-Q146, 4 groups x 4)
    p6_groups = parts_by_num[6].get("groups", [])
    if len(p6_groups) != 4:
        errors.append(f"Part 6 must have 4 groups, got {len(p6_groups)}")
    p6_expected_q = 131
    for idx, g in enumerate(p6_groups, 1):
        passages = g.get("passages") or []
        if not passages:
            errors.append(f"Part 6 G{idx}: missing passage")
        joined_html = "\n".join(p.get("content", "") for p in passages)
        qs = g.get("questions", [])
        if [q["question_number"] for q in qs] != list(range(p6_expected_q, p6_expected_q + 4)):
            errors.append(f"Part 6 G{idx}: expected Q{p6_expected_q}..{p6_expected_q+3}")
        p6_expected_q += 4
        for q in qs:
            qn = q["question_number"]
            all_questions.append(q)
            if f"[[{qn}]]" not in joined_html:
                errors.append(f"Part 6 G{idx}: passage missing placeholder [[{qn}]]")
            opts = q.get("options", {})
            if sorted(opts.keys()) != ["A", "B", "C", "D"] or any(not str(v).strip() for v in opts.values()):
                errors.append(f"Q{qn} (Part 6): invalid/empty options A-D")
            if q.get("correct_option") not in ("A", "B", "C", "D"):
                errors.append(f"Q{qn} (Part 6): invalid correct_option")
            else:
                answer_sequence.append((qn, q["correct_option"]))
            exp_err = check_explanation_consistency(qn, q.get("correct_option", ""), q.get("explanation") or "")
            if exp_err:
                errors.append(exp_err)

    # Part 7 (Q147-Q200, 15 groups = 54 questions)
    p7_groups = parts_by_num[7].get("groups", [])
    if len(p7_groups) != 15:
        errors.append(f"Part 7 must have 15 groups (10 single + 2 double + 3 triple), got {len(p7_groups)}")
    p7_q_nums: list[int] = []
    for idx, g in enumerate(p7_groups, 1):
        passages = g.get("passages") or []
        expected_docs = 1 if idx <= 10 else (2 if idx <= 12 else 3)
        if len(passages) != expected_docs:
            errors.append(f"Part 7 G{idx}: expected {expected_docs} document(s), got {len(passages)}")
        joined_html = "\n".join(p.get("content", "") for p in passages)
        qs = g.get("questions", [])
        if idx > 10 and len(qs) != 5:
            errors.append(f"Part 7 multi-passage G{idx}: expected 5 questions, got {len(qs)}")
        for q in qs:
            qn = q["question_number"]
            p7_q_nums.append(qn)
            all_questions.append(q)
            content = (q.get("content") or "").strip()
            if not content:
                errors.append(f"Q{qn} (Part 7): missing question content")
            if "[1]" in content and "[2]" in content and "[3]" in content and "[4]" in content:
                for tag in ("[1]", "[2]", "[3]", "[4]"):
                    if tag not in joined_html:
                        errors.append(f"Q{qn} (Part 7 G{idx}): sentence insertion asks for {tag} not found in passage HTML!")
            opts = q.get("options", {})
            if sorted(opts.keys()) != ["A", "B", "C", "D"] or any(not str(v).strip() for v in opts.values()):
                errors.append(f"Q{qn} (Part 7): invalid/empty options A-D")
            if len({normalize_text(str(v)) for v in opts.values()}) != 4:
                errors.append(f"Q{qn} (Part 7): duplicate option text detected")
            if q.get("correct_option") not in ("A", "B", "C", "D"):
                errors.append(f"Q{qn} (Part 7): invalid correct_option")
            else:
                answer_sequence.append((qn, q["correct_option"]))
            exp_err = check_explanation_consistency(qn, q.get("correct_option", ""), q.get("explanation") or "")
            if exp_err:
                errors.append(exp_err)

    if p7_q_nums != list(range(147, 201)):
        errors.append(f"Part 7 must cover Q147..Q200 (54 questions), got count={len(p7_q_nums)}")

    # Check overall numbering & answer distribution
    if len(all_questions) != 200:
        errors.append(f"Total questions must be 200, got {len(all_questions)}")
    key_counts = Counter(opt for _, opt in answer_sequence)
    for k, lo, hi in [("A", 35, 68), ("B", 35, 68), ("C", 35, 68), ("D", 28, 60)]:
        if not (lo <= key_counts[k] <= hi):
            warnings.append(f"Answer key {k} count is {key_counts[k]} (recommended {lo}..{hi})")

    # Check consecutive identical answer streaks >= 4
    streak = 1
    for i in range(1, len(answer_sequence)):
        if answer_sequence[i][1] == answer_sequence[i - 1][1]:
            streak += 1
            if streak >= 4:
                warnings.append(
                    f"4+ identical consecutive answers ({answer_sequence[i][1]}) ending at Q{answer_sequence[i][0]}"
                )
        else:
            streak = 1

    # Check audio files if requested
    if check_audio:
        for part_num in (1, 2):
            for q in parts_by_num[part_num]["questions"]:
                u = q.get("audio_url") or ""
                if not u or not (ROOT / "public" / u.lstrip("/")).exists():
                    errors.append(f"Q{q['question_number']}: missing audio file {u}")
                if (q.get("audio_start_ms") is None) or (q.get("audio_end_ms") is None) or q["audio_start_ms"] >= q["audio_end_ms"]:
                    errors.append(f"Q{q['question_number']}: invalid audio cue-points")
        for part_num in (3, 4):
            for g in parts_by_num[part_num]["groups"]:
                u = g.get("audio_url") or ""
                if not u or not (ROOT / "public" / u.lstrip("/")).exists():
                    errors.append(f"Part {part_num} G{g['order_index']}: missing audio file {u}")
                if (g.get("audio_start_ms") is None) or (g.get("audio_end_ms") is None) or g["audio_start_ms"] >= g["audio_end_ms"]:
                    errors.append(f"Part {part_num} G{g['order_index']}: invalid audio cue-points")

    summary = {
        "slug": data.get("slug"),
        "difficulty": data.get("difficulty"),
        "keys": dict(sorted(key_counts.items())),
        "accents": dict(sorted(accents_seen.items())),
        "p3_three_spk": p3_three_spk,
        "p3_graphics": p3_graphics,
        "p3_quotes": p3_quotes,
        "p4_graphics": p4_graphics,
    }
    return errors, warnings, summary


def check_cross_test_duplicates(paths: list[Path]) -> list[str]:
    seen_p2: dict[str, str] = {}
    seen_p5: dict[str, str] = {}
    seen_tr: dict[str, str] = {}
    dups: list[str] = []

    for p in paths:
        data = json.loads(p.read_text(encoding="utf-8"))
        slug = data.get("slug", p.name)
        parts = {b["part"]: b for b in data.get("parts", [])}
        for q in parts.get(2, {}).get("questions", []):
            first_line = (q.get("transcript") or "").splitlines()[0] if q.get("transcript") else ""
            key = normalize_text(first_line)
            if key in seen_p2:
                dups.append(f"Duplicate Part 2 prompt: {slug} Q{q['question_number']} == {seen_p2[key]}: {first_line!r}")
            else:
                seen_p2[key] = f"{slug} Q{q['question_number']}"
        for q in parts.get(5, {}).get("questions", []):
            key = normalize_text(q.get("content") or "")
            if key in seen_p5:
                dups.append(f"Duplicate Part 5 stem: {slug} Q{q['question_number']} == {seen_p5[key]}")
            else:
                seen_p5[key] = f"{slug} Q{q['question_number']}"
        for part_num in (3, 4):
            for g in parts.get(part_num, {}).get("groups", []):
                tr = normalize_text(g.get("transcript") or "")[:120]
                if tr in seen_tr:
                    dups.append(f"Duplicate Part {part_num} transcript: {slug} G{g['order_index']} == {seen_tr[tr]}")
                else:
                    seen_tr[tr] = f"{slug} P{part_num}G{g['order_index']}"
    return dups


def main() -> int:
    args = sys.argv[1:]
    check_audio = "--check-audio" in args
    check_images = "--no-images" not in args
    files = [Path(a) for a in args if not a.startswith("--")]
    if not files:
        files = sorted((ROOT / "database/data").glob("toeic_2026_full_test_*.json"))

    total_errors = 0
    for f in files:
        errs, warns, summary = validate_single_test(f, check_images=check_images, check_audio=check_audio)
        status = "PASS" if not errs else f"FAIL ({len(errs)} errors)"
        print(f"[{status}] {f.name} | {summary}")
        for e in errs:
            print(f"  ERROR: {e}")
        for w in warns:
            print(f"  WARN:  {w}")
        total_errors += len(errs)

    if len(files) > 1:
        dups = check_cross_test_duplicates(files)
        if dups:
            print(f"[FAIL] Cross-test duplicates ({len(dups)}):")
            for d in dups[:25]:
                print(f"  DUP: {d}")
            total_errors += len(dups)
        else:
            print(f"[PASS] Cross-test deduplication across {len(files)} tests: 0 duplicates!")

    return 0 if total_errors == 0 else 1


if __name__ == "__main__":
    raise SystemExit(main())
