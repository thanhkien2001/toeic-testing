#!/usr/bin/env python3
"""
Multi-accent Neural TTS + FFmpeg audio pipeline for Lexis TOEIC.
Supports generating per-question / per-group MP3 clips and stitching full.mp3
with exact cue-points for any test number (e.g. --tests 02 03 ... or --all).

Includes strict pre-TTS Listening Alignment assertions:
- Zero narrator fallback on Part 1-4 lines
- Exact label verification (Part 1: A-D, Part 2: Q+A-C, Part 3/4: valid role+accent)
- Distinct TTS voices for every speaker inside each Part 3 conversation
"""

from __future__ import annotations

import argparse
import asyncio
import json
import re
import subprocess
import sys
from pathlib import Path

import edge_tts
import imageio_ffmpeg
from mutagen.mp3 import MP3

ROOT = Path(__file__).resolve().parent.parent
FFMPEG = imageio_ffmpeg.get_ffmpeg_exe()

NARRATOR = "en-US-AndrewNeural"

# Diverse US voice pools rotated per test so Tests 01..10 feature rich voice variety
US_FEMALE_POOL = [
    ("en-US-JennyNeural", "en-US-AvaNeural"),
    ("en-US-AriaNeural", "en-US-EmmaNeural"),
    ("en-US-MichelleNeural", "en-US-JennyNeural"),
    ("en-US-AvaNeural", "en-US-AriaNeural"),
    ("en-US-EmmaNeural", "en-US-MichelleNeural"),
]

US_MALE_POOL = [
    ("en-US-GuyNeural", "en-US-ChristopherNeural"),
    ("en-US-BrianNeural", "en-US-EricNeural"),
    ("en-US-RogerNeural", "en-US-SteffanNeural"),
    ("en-US-ChristopherNeural", "en-US-BrianNeural"),
    ("en-US-EricNeural", "en-US-GuyNeural"),
]

PART2_VOICES = [
    ("en-US-JennyNeural", "en-GB-OliverNeural"),
    ("en-GB-HollieNeural", "en-US-GuyNeural"),
    ("en-AU-WilliamMultilingualNeural", "en-CA-ClaraNeural"),
    ("en-CA-LiamNeural", "en-AU-NatashaNeural"),
    ("en-US-BrianNeural", "en-GB-HollieNeural"),
    ("en-AU-NatashaNeural", "en-US-ChristopherNeural"),
    ("en-US-AriaNeural", "en-CA-LiamNeural"),
    ("en-GB-OliverNeural", "en-US-EmmaNeural"),
    ("en-CA-ClaraNeural", "en-US-EricNeural"),
    ("en-US-MichelleNeural", "en-AU-WilliamMultilingualNeural"),
]

PART1_VOICES = [
    "en-US-JennyNeural",
    "en-GB-OliverNeural",
    "en-AU-NatashaNeural",
    "en-CA-LiamNeural",
    "en-GB-HollieNeural",
    "en-US-BrianNeural",
    "en-AU-WilliamMultilingualNeural",
    "en-CA-ClaraNeural",
    "en-US-AriaNeural",
    "en-US-EricNeural",
]

DIRECTIONS = {
    1: "Listening Test. Part 1. Directions: For each question in this part, you will hear four statements about a picture in your test book. Select the one statement that best describes what you see in the picture.",
    2: "Part 2. Directions: You will hear a question or statement and three responses spoken in English. Select the best response to the question or statement.",
    3: "Part 3. Directions: You will hear some conversations between two or more people. You will be asked to answer three questions about what the speakers say in each conversation.",
    4: "Part 4. Directions: You will hear some talks given by a single speaker. You will be asked to answer three questions about what the speaker says in each talk.",
}


def build_voice_map(test_num: int) -> dict[tuple[str, str], str]:
    uf1, uf2 = US_FEMALE_POOL[(test_num - 1) % len(US_FEMALE_POOL)]
    um1, um2 = US_MALE_POOL[(test_num - 1) % len(US_MALE_POOL)]
    return {
        ("W", "US"): uf1,
        ("W1", "US"): uf1,
        ("W2", "US"): uf2,
        ("M", "US"): um1,
        ("M1", "US"): um1,
        ("M2", "US"): um2,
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


SEM = asyncio.Semaphore(4)

FALLBACK_VOICE = {
    "en-AU-WilliamMultilingualNeural": "en-NZ-MitchellNeural",
    "en-AU-NatashaNeural": "en-NZ-MollyNeural",
    "en-GB-OliverNeural": "en-IE-ConnorNeural",
    "en-GB-HollieNeural": "en-IE-EmilyNeural",
    "en-CA-LiamNeural": "en-US-BrianNeural",
    "en-CA-ClaraNeural": "en-US-JennyNeural",
}


async def synth_tts(text: str, voice: str, out_path: Path) -> Path:
    if out_path.exists() and out_path.stat().st_size > 200:
        return out_path
    out_path.parent.mkdir(parents=True, exist_ok=True)
    for attempt in range(6):
        use_voice = voice if attempt < 4 else FALLBACK_VOICE.get(voice, "en-US-JennyNeural")
        try:
            async with SEM:
                comm = edge_tts.Communicate(text=text.strip(), voice=use_voice, rate="+0%")
                await comm.save(str(out_path))
            if out_path.exists() and out_path.stat().st_size > 200:
                return out_path
        except Exception as exc:
            if attempt == 5:
                raise RuntimeError(f"TTS failed for {out_path}: {exc}") from exc
            await asyncio.sleep(2.0 * (attempt + 1))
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


def concat_mp3(parts: list[Path], out_path: Path, tmp_dir: Path) -> int:
    out_path.parent.mkdir(parents=True, exist_ok=True)
    list_file = tmp_dir / f"{out_path.stem}.concat.txt"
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


def parse_labeled_lines_strict(transcript: str, mode: str) -> list[tuple[str, str]]:
    """Strict parser that rejects any unparsed fallback line to guarantee zero audio misalignment."""
    results: list[tuple[str, str]] = []
    for raw in transcript.strip().splitlines():
        line = raw.strip()
        if not line:
            continue
        if mode == "part1":
            m_opt = re.match(r"^\(([A-D])\)\s+(.+)$", line)
            if not m_opt:
                raise ValueError(f"Invalid Part 1 line: {line!r}")
            results.append((m_opt.group(1), m_opt.group(2).strip()))
        elif mode == "part2":
            m_q = re.match(r"^Q:\s+(.+)$", line)
            if m_q:
                results.append(("Q", m_q.group(1).strip()))
                continue
            m_opt = re.match(r"^\(([A-C])\)\s+(.+)$", line)
            if m_opt:
                results.append((m_opt.group(1), m_opt.group(2).strip()))
                continue
            raise ValueError(f"Invalid Part 2 line: {line!r}")
        else:
            m_spk = re.match(r"^([MW][12]?)\s*\(([A-Z]{2})\):\s+(.+)$", line)
            if not m_spk:
                raise ValueError(f"Invalid Part 3/4 line: {line!r}")
            results.append((f"{m_spk.group(1)}:{m_spk.group(2)}", m_spk.group(3).strip()))

    if mode == "part1" and [k for k, _ in results] != ["A", "B", "C", "D"]:
        raise ValueError(f"Part 1 labels mismatch: {[k for k, _ in results]}")
    if mode == "part2" and [k for k, _ in results] != ["Q", "A", "B", "C"]:
        raise ValueError(f"Part 2 labels mismatch: {[k for k, _ in results]}")
    if mode in ("part3", "part4") and not results:
        raise ValueError("Empty Part 3/4 transcript")
    return results


async def build_part1_item(
    q: dict, test_num: int, out_dir: Path, tmp_dir: Path, sil_06: Path, sil_10: Path, sil_35: Path
) -> Path:
    n = q["question_number"]
    out = out_dir / f"p1_q{n:02d}.mp3"
    if out.exists() and out.stat().st_size > 1000:
        return out

    voice = PART1_VOICES[(n - 1 + test_num * 3) % len(PART1_VOICES)]
    seg_dir = tmp_dir / f"p1_q{n:02d}"
    intro = await synth_tts(
        f"Number {n}. Look at the picture marked number {n} in your test book.",
        NARRATOR,
        seg_dir / "intro.mp3",
    )
    lines = parse_labeled_lines_strict(q["transcript"], "part1")
    opt_tasks = [
        synth_tts(f"{label}. {txt}", voice, seg_dir / f"opt_{label}.mp3")
        for label, txt in lines
    ]
    opt_files = await asyncio.gather(*opt_tasks)

    seq = [intro, sil_10]
    for idx, f in enumerate(opt_files):
        seq.append(f)
        seq.append(sil_06 if idx < len(opt_files) - 1 else sil_35)
    concat_mp3(seq, out, tmp_dir)
    return out


async def build_part2_item(
    q: dict, test_num: int, out_dir: Path, tmp_dir: Path, sil_05: Path, sil_10: Path, sil_35: Path
) -> Path:
    n = q["question_number"]
    out = out_dir / f"p2_q{n:02d}.mp3"
    if out.exists() and out.stat().st_size > 1000:
        return out

    q_voice, a_voice = PART2_VOICES[(n - 7 + test_num * 2) % len(PART2_VOICES)]
    seg_dir = tmp_dir / f"p2_q{n:02d}"
    intro = await synth_tts(f"Number {n}.", NARRATOR, seg_dir / "intro.mp3")

    lines = parse_labeled_lines_strict(q["transcript"], "part2")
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
    concat_mp3(seq, out, tmp_dir)
    return out


async def build_group_item(
    part: int,
    g: dict,
    voice_map: dict[tuple[str, str], str],
    out_dir: Path,
    tmp_dir: Path,
    sil_04: Path,
    sil_10: Path,
    sil_45: Path,
) -> Path:
    idx = g["order_index"]
    out = out_dir / f"p{part}_g{idx:02d}.mp3"
    if out.exists() and out.stat().st_size > 1000:
        return out

    seg_dir = tmp_dir / f"p{part}_g{idx:02d}"
    q_nums = [q["question_number"] for q in g["questions"]]
    kind_word = "conversation" if part == 3 else "talk"
    intro_text = f"Questions {q_nums[0]} through {q_nums[-1]} refer to the following {kind_word}."
    if g.get("has_graphic"):
        intro_text = f"Questions {q_nums[0]} through {q_nums[-1]} refer to the following {kind_word} and graphic."

    lines = parse_labeled_lines_strict(g["transcript"], f"part{part}")

    # Guarantee distinct voices for distinct speakers inside the conversation
    tag_to_voice: dict[str, str] = {}
    for tag, _ in lines:
        role, accent = tag.split(":", 1)
        voice = voice_map.get((role, accent))
        if not voice:
            raise ValueError(f"Unknown voice mapping for {tag}")
        tag_to_voice[tag] = voice
    if part == 3 and len(set(tag_to_voice.values())) != len(tag_to_voice):
        raise ValueError(f"Part 3 G{idx} speaker voice collision: {tag_to_voice}")

    intro_task = synth_tts(intro_text, NARRATOR, seg_dir / "intro.mp3")
    turn_tasks = [
        synth_tts(txt, tag_to_voice[tag], seg_dir / f"turn_{i:02d}.mp3")
        for i, (tag, txt) in enumerate(lines)
    ]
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

    concat_mp3(seq, out, tmp_dir)
    return out


async def process_test(test_num: int) -> None:
    tag = f"{test_num:02d}"
    json_path = ROOT / f"database/data/toeic_2026_full_test_{tag}.json"
    out_dir = ROOT / f"public/audio/test-{tag}"
    tmp_dir = ROOT / f"storage/app/audio_build/test-{tag}"
    shared_dir = ROOT / "storage/app/audio_build/shared"

    if not json_path.exists():
        raise FileNotFoundError(f"Test JSON not found: {json_path}")

    out_dir.mkdir(parents=True, exist_ok=True)
    tmp_dir.mkdir(parents=True, exist_ok=True)
    shared_dir.mkdir(parents=True, exist_ok=True)

    data = json.loads(json_path.read_text(encoding="utf-8"))
    voice_map = build_voice_map(test_num)

    # Reusable shared silence & direction clips
    sil_04 = make_silence(0.4, shared_dir / "sil_04.mp3")
    sil_05 = make_silence(0.5, shared_dir / "sil_05.mp3")
    sil_06 = make_silence(0.6, shared_dir / "sil_06.mp3")
    sil_10 = make_silence(1.0, shared_dir / "sil_10.mp3")
    sil_35 = make_silence(3.2, shared_dir / "sil_35.mp3")
    sil_45 = make_silence(4.5, shared_dir / "sil_45.mp3")

    print(f"[test-{tag}] 1/4 Preparing Part Directions...", flush=True)
    dir_files: dict[int, Path] = {}
    for p_num, text in DIRECTIONS.items():
        d_raw = await synth_tts(text, NARRATOR, shared_dir / f"dir_p{p_num}_raw.mp3")
        d_out = out_dir / f"directions_p{p_num}.mp3"
        if not (d_out.exists() and d_out.stat().st_size > 1000):
            concat_mp3([d_raw, sil_10], d_out, tmp_dir)
        dir_files[p_num] = d_out

    parts_by_num = {b["part"]: b for b in data["parts"]}

    print(f"[test-{tag}] 2/4 Synthesizing Part 1 (6) & Part 2 (25) clips...", flush=True)
    p1_files = await asyncio.gather(
        *[
            build_part1_item(q, test_num, out_dir, tmp_dir, sil_06, sil_10, sil_35)
            for q in parts_by_num[1]["questions"]
        ]
    )
    p2_files = await asyncio.gather(
        *[
            build_part2_item(q, test_num, out_dir, tmp_dir, sil_05, sil_10, sil_35)
            for q in parts_by_num[2]["questions"]
        ]
    )

    print(f"[test-{tag}] 3/4 Synthesizing Part 3 (13) & Part 4 (10) groups...", flush=True)
    p3_files = await asyncio.gather(
        *[
            build_group_item(3, g, voice_map, out_dir, tmp_dir, sil_04, sil_10, sil_45)
            for g in parts_by_num[3]["groups"]
        ]
    )
    p4_files = await asyncio.gather(
        *[
            build_group_item(4, g, voice_map, out_dir, tmp_dir, sil_04, sil_10, sil_45)
            for g in parts_by_num[4]["groups"]
        ]
    )

    print(f"[test-{tag}] 4/4 Stitching full.mp3 & syncing exact cue-points...", flush=True)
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

    url_prefix = f"/audio/test-{tag}"

    add_clip(dir_files[1])
    for q, f in zip(parts_by_num[1]["questions"], p1_files):
        s, e = add_clip(f)
        q["audio_url"] = f"{url_prefix}/{f.name}"
        q["audio_start_ms"] = s
        q["audio_end_ms"] = e

    add_clip(dir_files[2])
    for q, f in zip(parts_by_num[2]["questions"], p2_files):
        s, e = add_clip(f)
        q["audio_url"] = f"{url_prefix}/{f.name}"
        q["audio_start_ms"] = s
        q["audio_end_ms"] = e

    add_clip(dir_files[3])
    for g, f in zip(parts_by_num[3]["groups"], p3_files):
        s, e = add_clip(f)
        url = f"{url_prefix}/{f.name}"
        g["audio_url"] = url
        g["audio_start_ms"] = s
        g["audio_end_ms"] = e
        for q in g["questions"]:
            q["audio_url"] = url
            q["audio_start_ms"] = s
            q["audio_end_ms"] = e

    add_clip(dir_files[4])
    for g, f in zip(parts_by_num[4]["groups"], p4_files):
        s, e = add_clip(f)
        url = f"{url_prefix}/{f.name}"
        g["audio_url"] = url
        g["audio_start_ms"] = s
        g["audio_end_ms"] = e
        for q in g["questions"]:
            q["audio_url"] = url
            q["audio_start_ms"] = s
            q["audio_end_ms"] = e

    full_mp3 = out_dir / "full.mp3"
    full_dur_ms = concat_mp3(master_seq, full_mp3, tmp_dir)

    data["full_audio_url"] = f"{url_prefix}/full.mp3"
    data["full_audio_duration_ms"] = full_dur_ms
    json_path.write_text(json.dumps(data, ensure_ascii=False, indent=2), encoding="utf-8")

    size_mb = full_mp3.stat().st_size / (1024 * 1024)
    print(f"[test-{tag}] DONE! full.mp3 = {size_mb:.2f} MB, duration = {full_dur_ms/60000:.2f} min", flush=True)


async def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--tests", nargs="+", type=int, help="Test numbers to synthesize, e.g. 2 3 4")
    parser.add_argument("--all", action="store_true", help="Synthesize all toeic_2026_full_test_*.json")
    args = parser.parse_args()

    if args.all:
        nums = sorted(
            int(m.group(1))
            for p in (ROOT / "database/data").glob("toeic_2026_full_test_*.json")
            if (m := re.search(r"_(\d+)\.json$", p.name))
        )
    elif args.tests:
        nums = args.tests
    else:
        nums = [1]

    for num in nums:
        await process_test(num)


if __name__ == "__main__":
    asyncio.run(main())
