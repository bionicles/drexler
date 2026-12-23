#!/usr/bin/env python3
"""Turns narration/script.json into one audio file and one timeline.

    python3 tools/narrate.py            speak changed lines, then rebuild the outputs
    python3 tools/narrate.py --silent   no API calls: estimate timings from the text

Each line is spoken once and cached by content, so editing a sentence costs one sentence.
Outputs: web/public/narration.mp3 and narration/timeline.json, which both the app's captions and the
simulation's choreography read, so picture and voice cannot drift apart.
"""
import argparse
import array
import base64
import hashlib
import json
import re
import subprocess
import tempfile
import urllib.error
import urllib.request
from pathlib import Path

from keys import ROOT, key

SCRIPT = ROOT / "narration/script.json"
TIMELINE = ROOT / "narration/timeline.json"
AUDIO = ROOT / "web/public/narration.mp3"
CACHE = ROOT / "narration/cache"
LEAD_IN = 1.0  # seconds of quiet before the first line
SETTINGS = {"stability": 0.5, "similarity_boost": 0.8, "style": 0.15, "use_speaker_boost": True, "speed": 0.98}


def speak(script: dict, before: str, text: str, after: str) -> dict:
    """One line as {'audio_base64', 'alignment'}; neighbours are passed so intonation flows."""
    body = {
        "text": text,
        "model_id": script["model"],
        "voice_settings": SETTINGS,
        "previous_text": before,
        "next_text": after,
    }
    digest = hashlib.sha256(json.dumps([script["voice"], body], sort_keys=True).encode()).hexdigest()[:16]
    cached = CACHE / f"{digest}.json"
    if not cached.exists():
        request = urllib.request.Request(
            f"https://api.elevenlabs.io/v1/text-to-speech/{script['voice']}/with-timestamps?output_format=mp3_44100_128",
            data=json.dumps(body).encode(),
            headers={"xi-api-key": key("ELEVENLABS_API_KEY"), "Content-Type": "application/json"},
        )
        try:
            reply = json.load(urllib.request.urlopen(request, timeout=120))
        except urllib.error.HTTPError as error:
            raise SystemExit(f"ElevenLabs said {error.code}: {error.read().decode()[:400]}") from None
        CACHE.mkdir(parents=True, exist_ok=True)
        cached.write_text(json.dumps({k: reply[k] for k in ("audio_base64", "alignment")}))
        print("spoke:", text[:60])
    return json.loads(cached.read_text())


def words_from(alignment: dict) -> list[tuple[str, float, float]]:
    """Groups character timings into words, punctuation attached."""
    text = "".join(alignment["characters"])
    starts, ends = alignment["character_start_times_seconds"], alignment["character_end_times_seconds"]
    return [(m.group(), starts[m.start()], ends[m.end() - 1]) for m in re.finditer(r"\S+", text)]


def guess_words(text: str) -> list[tuple[str, float, float]]:
    """Plausible timings for working without the API."""
    clock, words = 0.0, []
    for word in text.split():
        length = 0.13 + 0.052 * len(word)
        words.append((word, clock, clock + length))
        clock += length + (0.35 if word[-1] in ".?!:" else 0.18 if word[-1] == "," else 0.03)
    return words


def last_sound(clip: Path, last_word: float) -> float:
    """When the last word, which begins at `last_word`, has been said.

    The service knows the next line, for the sake of intonation, and sometimes starts to say it. That comes after a
    pause; so whatever follows the first pause longer than any inside a word is not ours.
    """
    rate, step, pause, quiet = 16000, 320, 8, 0.0032  # 20 ms at a time; 160 ms below -50 dB
    raw = subprocess.check_output(
        ["ffmpeg", "-v", "error", "-i", str(clip), "-f", "s16le", "-ac", "1", "-ar", str(rate), "-"]
    )
    samples = array.array("h", raw)
    loud = [
        (sum(s * s for s in samples[i : i + step]) / step) ** 0.5 / 32768 > quiet
        for i in range(int(last_word * rate), len(samples) - step + 1, step)
    ]
    first = loud.index(True) if True in loud else 0
    for i in range(first, len(loud)):
        if not any(loud[i : i + pause]):
            return last_word + i * step / rate
    return last_word + len(loud) * step / rate


def seconds(path: Path) -> float:
    probe = ["ffprobe", "-v", "error", "-show_entries", "format=duration", "-of", "csv=p=0", str(path)]
    return float(subprocess.check_output(probe))


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--silent", action="store_true")
    silent = parser.parse_args().silent
    script = json.loads(SCRIPT.read_text())
    lines = [line for chapter in script["chapters"] for line in chapter["lines"]]
    texts = ["", *(line["text"] for line in lines), ""]

    clock, spoken, clips = LEAD_IN, {}, []
    with tempfile.TemporaryDirectory() as folder:
        for index, line in enumerate(lines):
            if silent:
                words = guess_words(line["text"])
                length = words[-1][2]
            else:
                reply = speak(script, texts[index], line["text"], texts[index + 2])
                clip = Path(folder) / f"{index:03}.mp3"
                clip.write_bytes(base64.b64decode(reply["audio_base64"]))
                words, length = words_from(reply["alignment"]), seconds(clip)
                clips.append((clip, clock, last_sound(clip, words[-1][1])))
            spoken[line["id"]] = {
                "id": line["id"],
                "start": round(clock, 3),
                "end": round(clock + length, 3),
                "words": [[word, round(clock + a, 3), round(clock + b, 3)] for word, a, b in words],
            }
            clock += length + line["pause"]
        if clips:
            mix(clips, clock)

    chapters = [
        {
            "id": chapter["id"],
            "title": chapter["title"],
            "start": 0.0 if not n else spoken[chapter["lines"][0]["id"]]["start"] - 0.4,
            "lines": [spoken[line["id"]] for line in chapter["lines"]],
        }
        for n, chapter in enumerate(script["chapters"])
    ]
    timeline = {"duration": round(clock, 3), "voiced": not silent, "voice": script["voice_name"], "chapters": chapters}
    TIMELINE.write_text(json.dumps(timeline, separators=(",", ":"), ensure_ascii=False) + "\n")
    print(f"{clock:.1f} s, {len(lines)} lines, {sum(len(line['words']) for line in spoken.values())} words")


def mix(clips: list[tuple[Path, float, float]], duration: float) -> None:
    """Places every clip at its start time, silences it after its last word, and evens out the loudness."""
    inputs = [part for clip, *_ in clips for part in ("-i", str(clip))]
    delays = [
        f"[{n}]afade=t=out:st={end:.3f}:d=0.08,adelay={round(start * 1000)}:all=1[c{n}]"
        for n, (_, start, end) in enumerate(clips)
    ]
    joined = "".join(f"[c{n}]" for n in range(len(clips)))
    graph = ";".join(delays) + f";{joined}amix=inputs={len(clips)}:normalize=0,loudnorm=I=-17:TP=-1.5,apad[out]"
    AUDIO.parent.mkdir(parents=True, exist_ok=True)
    subprocess.check_call([
        "ffmpeg", "-y", "-loglevel", "error", *inputs, "-filter_complex", graph, "-map", "[out]",
        "-t", f"{duration:.3f}", "-ac", "1", "-ar", "44100", "-b:a", "72k", str(AUDIO),
    ])


if __name__ == "__main__":
    main()
