#!/usr/bin/env python3
"""
Multi-accent Neural TTS + FFmpeg audio pipeline for BảnThi TOEIC.
Generates per-question / per-group MP3 clips and stitches full.mp3 with exact cue-points.
"""

import asyncio
import json
import os
import re
import subprocess
import sys
from pathlib import Path

import edge_tts
import imageio_ffmpeg
from mutagen.mp3 import MP3

ROOT = Path(__file__).resolve().parent.parent
JSON_PATH = ROOT / "database/data/toeic_2026_full_test_01.json"
OUT_DIR = ROOT / "public/audio/test-01"
TMP_DIR = ROOT / "storage/app/audio_build/test-01"
FFMPEG = imageio_ffmpeg.get_ffmpeg_exe()

NARRATOR = "en-US-AndrewNeural"

VOICE_MAP = {
    ("W", "US"): "en-US-JennyNeural",
    ("W1", "US"): "en-US-JennyNeural",
    ("W2", "US"): "en-US-AvaNeural",
    ("M", "US"): "en-US-GuyNeural",
    ("M1", "US"): "en-US-GuyNeural",
    ("M2", "US"): "en-US-ChristopherNeural",
    ("W", "UK"): "en-GB-HollieNeural",
    ("W1", "UK"): "en-GB-HollieNeural",
    ("W2", "UK"): "en-GB-HollieNeural",
    ("M", "UK"): "en-GB-OliverNeural",
    ("M1", "UK"): "en-GB-OliverNeural",
    ("M2", "UK"): "en-GB-OliverNeural",
    ("W", "AU"): "en-AU-NatashaNeural",
    ("W1", "AU"): "en-AU-NatashaNeural",
    ("W2", "AU"): "en-AU-NatashaNeural",
    ("M", "AU"): "en-AU-WilliamMultilingualNeural",
    ("M1", "AU"): "en-AU-WilliamMultilingualNeural",
    ("M2", "AU"): "en-AU-WilliamMultilingualNeural",
    ("W", "CA"): "en-CA-ClaraNeural",
    ("W1", "CA"): "en-CA-ClaraNeural",
    ("W2", "CA"): "en-CA-ClaraNeural",
    ("M", "CA"): "en-CA-LiamNeural",
    ("M1", "CA"): "en-CA-LiamNeural",
    ("M2", "CA"): "en-CA-LiamNeural",
}

PART2_VOICES = [
    ("en-US-JennyNeural", "en-GB-OliverNeural"),
    ("en-GB-HollieNeural", "en-US-GuyNeural"),
    ("en-AU-WilliamMultilingualNeural", "en-CA-ClaraNeural"),
    ("en-CA-LiamNeural", "en-AU-NatashaNeural"),
    ("en-US-GuyNeural", "en-GB-HollieNeural"),
    ("en-AU-NatashaNeural", "en-US-ChristopherNeural"),
]

PART1_VOICES = [
    "en-US-JennyNeural",
    "en-GB-OliverNeural",
    "en-AU-NatashaNeural",
    "en-CA-LiamNeural",
    "en-GB-HollieNeural",
    "en-US-GuyNeural",
]

DIRECTIONS = {
    1: "Listening Test. Part 1. Directions: For each question in this part, you will hear four statements about a picture in your test book. Select the one statement that best describes what you see in the picture.",
    2: "Part 2. Directions: You will hear a question or statement and three responses spoken in English. Select the best response to the question or statement.",
    3: "Part 3. Directions: You will hear some conversations between two or more people. You will be asked to answer three questions about what the speakers say in each conversation.",
    4: "Part 4. Directions: You will hear some talks given by a single speaker. You will be asked to answer three questions about what the speaker says in each talk.",
}

SEM = asyncio.Semaphore(4)


async def synth_tts(text: str, voice: str, out_path: Path) -> Path:
    if out_path.exists() and out_path.stat().st_size > 200:
        return out_path
    out_path.parent.mkdir(parents=True, exist_ok=True)
    for attempt in range(4):
        try:
            async with SEM:
                comm = edge_tts.Communicate(text=text.strip(), voice=voice, rate="+0%")
                await comm.save(str(out_path))
            if out_path.exists() and out_path.stat().st_size > 200:
                return out_path
        except Exception as exc:
            if attempt == 3:
                raise RuntimeError(f"TTS failed for {out_path.name}: {exc}") from exc
            await asyncio.sleep(1.5 * (attempt + 1))
    return out_path


def make_silence(duration_sec: float, out_path: Path) -> Path:
    if out_path.exists() and out_path.stat().st_size > 100:
        return out_path
    out_path.parent.mkdir(parents=True, exist_ok=True)
    subprocess.run(
        [
            FFMPEG,
            "-y",
            "-loglevel",
            "error",
            "-f",
            "lavfi",
            "-i",
            "anullsrc=r=24000:cl=mono",
            "-t",
            f"{duration_sec:.2f}",
            "-c:a",
            "libmp3lame",
            "-b:a",
            "64k",
            "-ar",
            "24000",
            "-ac",
            "1",
            str(out_path),
        ],
        check=True,
    )
    return out_path


def concat_mp3(parts: list[Path], out_path: Path) -> int:
    out_path.parent.mkdir(parents=True, exist_ok=True)
    list_file = TMP_DIR / f"{out_path.stem}.concat.txt"
    lines = [f"file '{p.resolve().as_posix()}'" for p in parts]
    list_file.write_text("\n".join(lines) + "\n", encoding="utf-8")

    subprocess.run(
        [
            FFMPEG,
            "-y",
            "-loglevel",
            "error",
            "-f",
            "concat",
            "-safe",
            "0",
            "-i",
            str(list_file),
            "-c:a",
            "libmp3lame",
            "-b:a",
            "64k",
            "-ar",
            "24000",
            "-ac",
            "1",
            str(out_path),
        ],
        check=True,
    )
    return int(round(MP3(str(out_path)).info.length * 1000))


def mp3_duration_ms(path: Path) -> int:
    return int(round(MP3(str(path)).info.length * 1000))


def parse_labeled_lines(transcript: str) -> list[tuple[str, str]]:
    """Parse lines like '(A) text', 'Q: text', 'W (US): text'."""
    results: list[tuple[str, str]] = []
    for raw in transcript.strip().splitlines():
        line = raw.strip()
        if not line:
            continue
        m_opt = re.match(r"^\(([A-D])\)\s*(.+)$", line)
        if m_opt:
            results.append((m_opt.group(1), m_opt.group(2)))
            continue
        m_q = re.match(r"^Q:\s*(.+)$", line)
        if m_q:
            results.append(("Q", m_q.group(1)))
            continue
        m_spk = re.match(r"^([MW][12]?)\s*\(([A-Z]{2})\):\s*(.+)$", line)
        if m_spk:
            results.append((f"{m_spk.group(1)}:{m_spk.group(2)}", m_spk.group(3)))
            continue
        results.append(("NARRATOR", line))
    return results


async def build_part1_item(q: dict, sil_06: Path, sil_10: Path, sil_35: Path) -> Path:
    n = q["question_number"]
    out = OUT_DIR / f"p1_q{n:02d}.mp3"
    if out.exists() and out.stat().st_size > 1000:
        return out

    voice = PART1_VOICES[(n - 1) % len(PART1_VOICES)]
    seg_dir = TMP_DIR / f"p1_q{n:02d}"
    intro = await synth_tts(
        f"Number {n}. Look at the picture marked number {n} in your test book.",
        NARRATOR,
        seg_dir / "intro.mp3",
    )
    lines = parse_labeled_lines(q["transcript"])
    opt_tasks = [
        synth_tts(f"{label}. {txt}", voice, seg_dir / f"opt_{label}.mp3")
        for label, txt in lines
    ]
    opt_files = await asyncio.gather(*opt_tasks)

    seq = [intro, sil_10]
    for idx, f in enumerate(opt_files):
        seq.append(f)
        seq.append(sil_06 if idx < len(opt_files) - 1 else sil_35)
    concat_mp3(seq, out)
    return out


async def build_part2_item(q: dict, sil_05: Path, sil_10: Path, sil_35: Path) -> Path:
    n = q["question_number"]
    out = OUT_DIR / f"p2_q{n:02d}.mp3"
    if out.exists() and out.stat().st_size > 1000:
        return out

    q_voice, a_voice = PART2_VOICES[(n - 7) % len(PART2_VOICES)]
    seg_dir = TMP_DIR / f"p2_q{n:02d}"
    intro = await synth_tts(f"Number {n}.", NARRATOR, seg_dir / "intro.mp3")

    lines = parse_labeled_lines(q["transcript"])
    tasks = []
    for label, txt in lines:
        if label == "Q":
            tasks.append(synth_tts(txt, q_voice, seg_dir / "q.mp3"))
        else:
            tasks.append(synth_tts(f"{label}. {txt}", a_voice, seg_dir / f"opt_{label}.mp3"))
    files = await asyncio.gather(*tasks)

    seq = [intro, sil_05, files[0], sil_10]
    for idx, f in enumerate(files[1:]):
        seq.append(f)
        seq.append(sil_05 if idx < len(files[1:]) - 1 else sil_35)
    concat_mp3(seq, out)
    return out


async def build_group_item(
    part: int, g: dict, sil_04: Path, sil_10: Path, sil_45: Path
) -> Path:
    idx = g["order_index"]
    out = OUT_DIR / f"p{part}_g{idx:02d}.mp3"
    if out.exists() and out.stat().st_size > 1000:
        return out

    seg_dir = TMP_DIR / f"p{part}_g{idx:02d}"
    q_nums = [q["question_number"] for q in g["questions"]]
    kind_word = "conversation" if part == 3 else "talk"
    intro_text = f"Questions {q_nums[0]} through {q_nums[-1]} refer to the following {kind_word}."
    if g.get("has_graphic"):
        intro_text = f"Questions {q_nums[0]} through {q_nums[-1]} refer to the following {kind_word} and graphic."

    intro_task = synth_tts(intro_text, NARRATOR, seg_dir / "intro.mp3")

    lines = parse_labeled_lines(g["transcript"])
    turn_tasks = []
    for i, (tag, txt) in enumerate(lines):
        if ":" in tag:
            role, accent = tag.split(":", 1)
            voice = VOICE_MAP.get((role, accent), "en-US-JennyNeural")
        else:
            voice = NARRATOR
        turn_tasks.append(synth_tts(txt, voice, seg_dir / f"turn_{i:02d}.mp3"))

    q_tasks = [
        synth_tts(
            f"Number {q['question_number']}. {q['content']}",
            NARRATOR,
            seg_dir / f"q_{q['question_number']}.mp3",
        )
        for q in g["questions"]
    ]

    all_files = await asyncio.gather(intro_task, *turn_tasks, *q_tasks)
    intro_file = all_files[0]
    turn_files = all_files[1 : 1 + len(turn_tasks)]
    q_files = all_files[1 + len(turn_tasks) :]

    seq = [intro_file, sil_10]
    for tf in turn_files:
        seq.extend([tf, sil_04])
    seq.append(sil_10)
    for qf in q_files:
        seq.extend([qf, sil_45])

    concat_mp3(seq, out)
    return out


async def main():
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    TMP_DIR.mkdir(parents=True, exist_ok=True)

    data = json.loads(JSON_PATH.read_text(encoding="utf-8"))

    # Pre-generate reusable silence segments
    sil_04 = make_silence(0.4, TMP_DIR / "sil_04.mp3")
    sil_05 = make_silence(0.5, TMP_DIR / "sil_05.mp3")
    sil_06 = make_silence(0.6, TMP_DIR / "sil_06.mp3")
    sil_10 = make_silence(1.0, TMP_DIR / "sil_10.mp3")
    sil_35 = make_silence(3.2, TMP_DIR / "sil_35.mp3")
    sil_45 = make_silence(4.5, TMP_DIR / "sil_45.mp3")

    print("1/4 Synthesizing Part Directions...")
    dir_files = {}
    for p_num, text in DIRECTIONS.items():
        d_raw = await synth_tts(text, NARRATOR, TMP_DIR / f"dir_p{p_num}_raw.mp3")
        d_out = OUT_DIR / f"directions_p{p_num}.mp3"
        concat_mp3([d_raw, sil_10], d_out)
        dir_files[p_num] = d_out

    parts_by_num = {b["part"]: b for b in data["parts"]}

    print("2/4 Synthesizing Part 1 (6) & Part 2 (25) clips...")
    p1_files = await asyncio.gather(
        *[build_part1_item(q, sil_06, sil_10, sil_35) for q in parts_by_num[1]["questions"]]
    )
    p2_files = await asyncio.gather(
        *[build_part2_item(q, sil_05, sil_10, sil_35) for q in parts_by_num[2]["questions"]]
    )

    print("3/4 Synthesizing Part 3 (13 multi-speaker dialogues) & Part 4 (10 talks)...")
    p3_files = await asyncio.gather(
        *[build_group_item(3, g, sil_04, sil_10, sil_45) for g in parts_by_num[3]["groups"]]
    )
    p4_files = await asyncio.gather(
        *[build_group_item(4, g, sil_04, sil_10, sil_45) for g in parts_by_num[4]["groups"]]
    )

    print("4/4 Stitching full.mp3 & recording exact cue-points...")
    master_seq: list[Path] = []
    cursor_ms = 0

    def add_clip(path: Path) -> tuple[int, int]:
        nonlocal cursor_ms
        dur = mp3_duration_ms(path)
        start = cursor_ms
        end = cursor_ms + dur
        cursor_ms = end
        master_seq.append(path)
        return start, end

    # Part 1
    add_clip(dir_files[1])
    for q, f in zip(parts_by_num[1]["questions"], p1_files):
        s, e = add_clip(f)
        q["audio_url"] = f"/audio/test-01/{f.name}"
        q["audio_start_ms"] = s
        q["audio_end_ms"] = e

    # Part 2
    add_clip(dir_files[2])
    for q, f in zip(parts_by_num[2]["questions"], p2_files):
        s, e = add_clip(f)
        q["audio_url"] = f"/audio/test-01/{f.name}"
        q["audio_start_ms"] = s
        q["audio_end_ms"] = e

    # Part 3
    add_clip(dir_files[3])
    for g, f in zip(parts_by_num[3]["groups"], p3_files):
        s, e = add_clip(f)
        url = f"/audio/test-01/{f.name}"
        g["audio_url"] = url
        g["audio_start_ms"] = s
        g["audio_end_ms"] = e
        for q in g["questions"]:
            q["audio_url"] = url
            q["audio_start_ms"] = s
            q["audio_end_ms"] = e

    # Part 4
    add_clip(dir_files[4])
    for g, f in zip(parts_by_num[4]["groups"], p4_files):
        s, e = add_clip(f)
        url = f"/audio/test-01/{f.name}"
        g["audio_url"] = url
        g["audio_start_ms"] = s
        g["audio_end_ms"] = e
        for q in g["questions"]:
            q["audio_url"] = url
            q["audio_start_ms"] = s
            q["audio_end_ms"] = e

    full_mp3 = OUT_DIR / "full.mp3"
    full_dur_ms = concat_mp3(master_seq, full_mp3)

    data["full_audio_url"] = "/audio/test-01/full.mp3"
    data["full_audio_duration_ms"] = full_dur_ms
    JSON_PATH.write_text(json.dumps(data, ensure_ascii=False, indent=2), encoding="utf-8")

    # Emit SQL sync script so live MySQL gets updated cleanly
    sql_lines = [
        "START TRANSACTION;",
        f"SET @tid = (SELECT id FROM tests WHERE slug = '{data['slug']}' LIMIT 1);",
        f"UPDATE tests SET full_audio_url = '/audio/test-01/full.mp3', full_audio_duration_ms = {full_dur_ms} WHERE id = @tid;",
    ]
    for part_num in (1, 2):
        for q in parts_by_num[part_num]["questions"]:
            sql_lines.append(
                f"UPDATE questions SET audio_url = '{q['audio_url']}', audio_start_ms = {q['audio_start_ms']}, audio_end_ms = {q['audio_end_ms']} WHERE test_id = @tid AND question_number = {q['question_number']};"
            )
    for part_num in (3, 4):
        for g in parts_by_num[part_num]["groups"]:
            sql_lines.append(
                f"UPDATE question_groups SET audio_url = '{g['audio_url']}', audio_start_ms = {g['audio_start_ms']}, audio_end_ms = {g['audio_end_ms']} WHERE test_id = @tid AND part = {part_num} AND order_index = {g['order_index']};"
            )
            for q in g["questions"]:
                sql_lines.append(
                    f"UPDATE questions SET audio_url = '{q['audio_url']}', audio_start_ms = {q['audio_start_ms']}, audio_end_ms = {q['audio_end_ms']} WHERE test_id = @tid AND question_number = {q['question_number']};"
                )
    sql_lines.append("COMMIT;")
    sql_path = TMP_DIR / "sync_audio.sql"
    sql_path.write_text("\n".join(sql_lines) + "\n", encoding="utf-8")

    size_mb = full_mp3.stat().st_size / (1024 * 1024)
    print(f"DONE! full.mp3 = {size_mb:.2f} MB, duration = {full_dur_ms/60000:.2f} min")
    print(f"SQL sync file ready: {sql_path}")


if __name__ == "__main__":
    asyncio.run(main())
