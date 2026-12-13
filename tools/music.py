import argparse
import io
from pathlib import Path
import struct
import zlib

import numpy as np
import soundfile as sf

from music_score import NOTES, SONGS, harmony
from music_synth import RATE, drum, filter_audio, voice


ASSETS = Path(__file__).resolve().parents[1] / "assets" / "audio"
ARPEGGIOS = {
    "title": (0, 1, 2, 3, 4, 3, 2, 1),
    "train": (0, 2, 0, 3, 1, 2, 0, 4),
    "city": (4, 2, 1, 0, 3, 2, 1, 2),
    "elevator": (0, 1, 2, 3, 1, 2, 3, 4),
    "mine": (0, 3, 2, 1, 2, 1, 0, 1),
    "lab": (3, 0, 2, 1, 1, 2, 0, 3),
    "foundry": (0, 0, 2, 3, 0, 2, 3, 1),
    "fleet": (0, 2, 3, 4, 3, 2, 1, 2),
    "mind": (3, 1, 0, 2, 4, 1, 0, 2),
    "boss": (0, 3, 1, 2, 0, 4, 1, 2),
    "victory": (0, 1, 2, 3, 4, 3, 4, 2),
}


def rms(samples):
    return np.sqrt(np.mean(samples ** 2))


def periodic_filter(samples, cutoff, mode):
    padded = np.concatenate((samples[-RATE // 4:], samples))
    return filter_audio(padded, cutoff, mode)[-len(samples):]


def place(bus, offset, samples, level):
    start = offset % len(bus)
    count = min(len(bus) - start, len(samples))
    bus[start:start + count] += samples[:count] * level
    if count < len(samples):
        bus[:len(samples) - count] += samples[count:] * level


def melody(measure):
    line = measure.replace(" ", "")
    assert len(line) == 16
    for step, degree in enumerate(line):
        if degree in ".-":
            continue
        end = step + 1
        while end < 16 and line[end] == "-":
            end += 1
        yield step, degree, end - step


class Arrangement:
    def __init__(self, song):
        self.song = song
        self.step = 15 / song.bpm
        self.frames = round(self.step * 128 * len(song.form) * RATE)
        self.rhythm = np.zeros(self.frames)
        self.strings = np.zeros(self.frames)
        self.keys = np.zeros(self.frames)
        self.lead = np.zeros(self.frames)
        self.duck = np.ones(self.frames)
        self.origin = 0

    def sample(self, step):
        return round((self.origin + step) * self.step * RATE)

    def play(self, bus, step, instrument, note, length, level, slide=0):
        sound = voice(instrument, note, round(self.step * length, 5), slide)
        place(bus, self.sample(step), sound, level)

    def strike(self, step, kind, level):
        place(self.rhythm, self.sample(step), drum(kind), level)
        if kind == "kick":
            start = self.sample(step)
            count = min(round(RATE * 0.08), self.frames - start)
            self.duck[start:start + count] *= 1 - 0.36 * np.linspace(1, 0, count) ** 2

    def percussion(self, section, bar):
        name = self.song.name
        sparse = section == "C" and bar < 4
        half_time = section == "C" or (name in ("foundry", "boss", "mind") and section in "AR")
        fill = bar == 7
        if bar == 0 and not sparse:
            self.strike(0, "crash", 0.26)
        if bar == 4 and section in "Ch":
            self.strike(0, "crash", 0.23)
        if section == "C" and bar == 7:
            for step in range(16):
                self.strike(step, "snare", 0.12 + step * 0.031)
            return
        kicks = self.song.kicks[bar % 2]
        if sparse:
            kicks = (0, 2, 8, 10) if name == "mind" else (0, 7, 10)
        elif section == "B" and name not in ("train", "fleet", "boss"):
            kicks = (0, 4, 6, 8, 12, 14) if bar % 2 else (0, 4, 8, 12)
        for step in kicks:
            if not fill or step < 10:
                self.strike(step, "kick", 0.89 if step % 4 == 0 else 0.74)
        for step in ((8,) if half_time else (4, 12)):
            if not (fill and step == 12):
                self.strike(step + 0.05, "snare", 0.66 if not sparse else 0.46)
        if not sparse and bar % 4 in (1, 3):
            self.strike(6.07, "snare", 0.17)
        if bar == 3:
            self.strike(14, "snare", 0.37)
            self.strike(15, "snare", 0.51)
        if fill:
            pattern = ("snare", "snare", "tom1", "tom2", "tom2", "tom3")
            if section in "Rh":
                pattern = ("tom1", "tom1", "snare", "tom2", "tom3", "kick")
            for step, kind in enumerate(pattern, 10):
                self.strike(step, kind, 0.54 if step % 2 == 0 else 0.42)
        for step in range(0, 10 if fill else 16, 4 if sparse else 2):
            kind = "ride" if section in "Bh" else "hat"
            if step == 14 or (step == 6 and bar % 2):
                kind = "open"
            self.strike(step, kind, 0.14 if step % 4 else 0.095)
            if name in ("train", "lab", "boss") and section in "ARa" and step % 4:
                self.strike(step + 1, "hat", 0.065)
        if name in ("mine", "train", "foundry") and section in "ARa":
            for step in {"train": (2, 3, 10, 11), "mine": (0, 3, 6, 11, 14), "foundry": (0, 8)}[name]:
                self.strike(step, "rail", 0.16 if step % 2 == 0 else 0.09)
        if name == "train" and section in "ARa" and not fill:
            for step, kind in ((3, "tom1"), (6, "tom2"), (11, "tom1")):
                self.strike(step + 0.03, kind, 0.32 if bar % 2 else 0.21)
            if bar in (1, 5):
                for step, kind in enumerate(("tom1", "tom2", "tom3")):
                    self.strike(14 + step * 2 / 3, kind, 0.4)

    def band(self, section, bar, chord):
        song = self.song
        root = song.tonic + NOTES[chord]
        bass = root - 24 if root <= 67 else root - 36
        guitar = bass + 12
        third = 3 if chord in "14" else 4
        notes = (root, root + third, root + 7, root + 12, root + third + 12)
        sparse = section == "C" and bar < 4
        if song.name == "mine":
            if bar % 4 == 0:
                self.play(self.keys, 0, "wind", root + 12, 15, 0.09)
            if section in "RACa" and bar != 7:
                for step, offset in ((0, 24), (3, 19), (6, 12)):
                    self.play(self.keys, step, "frost", root + offset, 4, 0.17 if bar % 2 == 0 else 0.095)
        if song.name == "mind" and section in "CARa" and bar != 7:
            self.play(self.keys, 2.5, "hatch", root - 12, 4.7, 0.21 if sparse else 0.14)
            for step, offset in ((10, -5), (12, 0)):
                self.play(self.keys, step, "hatch", root + offset, 1.6, 0.18 if bar % 2 == 0 else 0.11)
        if section in "BhC" or song.name in ("city", "mind", "elevator"):
            for note in notes[:3]:
                self.play(self.keys, 0, "wash", note - 12, 15.9, 0.092 if section == "C" else 0.069)
        if not sparse:
            if section in "Bh":
                for step, length in ((0, 5.5), (6, 1.7), (8, 7.6)):
                    self.play(self.strings, step, "drive", guitar, length, 0.275)
            elif section != "C":
                for step, mark in enumerate(song.riff):
                    if mark == "." or (bar == 7 and step >= 10):
                        continue
                    hero = song.name in ("title", "train")
                    sustain = mark == "X" and (section == "R" or step % 8 == 0 or hero and step == 7)
                    offset = 7 if section == "R" and (step in (6, 11, 14) or step == 8 and bar % 2) else 0
                    length = 1.72 if sustain else 0.85
                    gain = 0.31 if mark == "X" else 0.23
                    if hero:
                        if sustain and section != "R":
                            length = 2.55 if step == 7 else 1.85
                        if section != "R" and step in (10, 14) and chord == "1":
                            offset = -2 if step == 10 else 3
                        gain *= 1.35
                    self.play(self.strings, step, "drive" if sustain else "mute",
                              guitar + offset, length, gain)
        bass_pattern = (0, 6, 8, 12) if sparse else range(0, 16, 2)
        for step in bass_pattern:
            offset = 0
            if (step in (6, 14) and section in "RBa") or (step % 4 and song.name in ("city", "lab")):
                offset = 12
            elif step == 10 and bar % 2:
                offset = 7
            length = 3.4 if sparse else 1.78
            if section == "R" and step in (0, 4, 12):
                self.play(self.strings, step + 1, "bass", bass, 0.78, 0.29)
                length = 0.76
            self.play(self.strings, step, "bass", bass + offset, length, 0.43 if step % 4 == 0 else 0.36)
        pattern = ARPEGGIOS[song.name]
        for step in range(0, 16, 1 if section in "RCa" else 2):
            if bar == 7 and step >= 12:
                break
            index = pattern[step % 8 if section in "RCa" else step // 2]
            note = notes[index]
            kind = "bell" if sparse or song.name == "city" else "pick"
            level = 0.19 if section in "RC" else 0.11
            self.play(self.keys, step + 0.04, kind, note, 2.4 if kind == "bell" else 1.4, level)

    def solo(self, section, bar, chord):
        song = self.song
        if section == "R":
            if bar % 2 == 0:
                return
            root = song.tonic + NOTES[chord]
            for step, offset in ((6, 7), (9, 12), (12, 7)):
                self.play(self.lead, step, "pulse", root + offset, 1.7, 0.26, -1)
            return
        if section == "C":
            if bar == 7:
                return
            root = song.tonic + NOTES[chord]
            self.play(self.lead, 0, "reed", root + 7, 9, 0.25, -2)
            self.play(self.lead, 11, "bell", root + 12, 4.9, 0.24)
            return
        phrase = song.theme if section in "Aa" else song.answer
        instrument = song.lead
        if section == "a":
            instrument = "flare" if song.lead in ("saw", "reed") else "saw"
        if section == "h":
            instrument = "pulse" if song.lead == "saw" else "saw"
        for step, degree, length in melody(phrase.split("|")[bar]):
            if section == "a" and step >= 8 and bar % 2 == 0:
                continue
            note = song.tonic + NOTES[degree]
            slide = -2 if length >= 4 and step % 4 == 0 else 0
            duration = length - 0.18
            if song.name in ("title", "train") and section == "A":
                self.play(self.lead, step, "chip", note, duration - 0.12, 0.46 if length >= 3 else 0.4)
                if length >= 3:
                    self.play(self.lead, step + 0.04, instrument, note - 12, duration, 0.23, slide)
                if bar in (1, 3, 5, 7) and length >= 3:
                    self.play(self.lead, step + 0.06, "pulse", song.tonic + harmony(degree), duration, 0.17)
            else:
                self.play(self.lead, step, instrument, note, duration, 0.345 if length >= 3 else 0.32, slide)
            if section == "h" or (section == "B" and length >= 4) or (section == "a" and bar % 2):
                lower = song.tonic + harmony(degree)
                self.play(self.lead, step + 0.07, "reed", lower, duration, 0.155)

    def render(self):
        for index, section in enumerate(self.song.form):
            chords = self.song.verse if section in "Aa" else self.song.chorus
            if section in "CR":
                chords = self.song.bridge
            for bar, chord in enumerate(chords):
                self.origin = index * 128 + bar * 16
                self.percussion(section, bar)
                self.band(section, bar, chord)
                self.solo(section, bar, chord)
        reflections = np.zeros(self.frames)
        for delay, level in ((0.037, 0.105), (0.061, 0.073), (0.092, 0.056), (0.127, 0.042)):
            reflections += np.roll(self.rhythm + self.lead + self.strings, round(delay * RATE)) * level
        echoes = self.lead + self.keys * 0.8
        for delay, level in ((3, 0.24), (6, 0.12), (9, 0.065)):
            reflections += np.roll(echoes, round(delay * self.step * RATE)) * level
        band = self.strings + self.keys + 1.14 * self.lead + periodic_filter(reflections, 3500, "lowpass")
        mix = periodic_filter(0.77 * self.rhythm + band * self.duck, 38, "highpass")
        mix = np.tanh(mix * (0.27 / rms(mix)))
        mix *= 0.19 / rms(mix)
        fade = np.concatenate((np.zeros(64), np.sin(np.linspace(0.0, np.pi / 2, 80)) ** 2))
        mix[:len(fade)] *= fade
        mix[-len(fade):] *= fade[::-1]
        return mix


def crc_value(octet):
    value = octet << 24
    for bit in range(8):
        value = ((value << 1) ^ (0x04C11DB7 if value & 0x80000000 else 0)) & 0xFFFFFFFF
    return value


CRC_TABLE = tuple(map(crc_value, range(256)))


def canonical_ogg(data, name):
    serial = zlib.crc32(name.encode("ascii"))
    offset = 0
    while offset < len(data):
        assert data[offset:offset + 4] == b"OggS"
        header_end = offset + 27 + data[offset + 26]
        page_end = header_end + sum(data[offset + 27:header_end])
        struct.pack_into("<I", data, offset + 14, serial)
        struct.pack_into("<I", data, offset + 22, 0)
        checksum = 0
        for octet in data[offset:page_end]:
            checksum = ((checksum << 8) & 0xFFFFFFFF) ^ CRC_TABLE[(checksum >> 24) ^ octet]
        struct.pack_into("<I", data, offset + 22, checksum)
        offset = page_end
    assert offset == len(data)
    return data


def encode(directory, name, samples, looping):
    output = io.BytesIO()
    with sf.SoundFile(output, "w", RATE, 1, format="OGG", subtype="VORBIS",
                      compression_level=0.72 if looping else 0.5) as encoder:
        for start in range(0, len(samples), 4096):
            encoder.write(samples[start:start + 4096])
    data = canonical_ogg(bytearray(output.getvalue()), name)
    decoded, rate = sf.read(io.BytesIO(data))
    assert rate == RATE and decoded.shape == samples.shape
    maximum = np.max(np.abs(decoded))
    assert maximum < 0.99, (name, maximum)
    if looping:
        assert abs(decoded[0] - decoded[-1]) < 0.02, (name, decoded[0], decoded[-1])
        assert 0.17 < rms(decoded) < 0.21
    print(f"{name:10} {len(samples) / RATE:6.2f}s  {len(data):7} bytes  "
          f"peak {maximum:.3f}  rms {rms(decoded):.3f}", flush=True)
    (directory / f"{name}.ogg").write_bytes(data)


def main():
    parser = argparse.ArgumentParser()
    names = [song.name for song in SONGS] + ["fx"]
    parser.add_argument("tracks", nargs="*", help=", ".join(names))
    parser.add_argument("--out", type=Path, default=ASSETS)
    options = parser.parse_args()
    unknown = set(options.tracks) - set(names)
    if unknown:
        parser.error("Unknown track " + ", ".join(sorted(unknown)))
    options.out.mkdir(parents=True, exist_ok=True)
    for song in SONGS:
        if not options.tracks or song.name in options.tracks:
            encode(options.out, song.name, Arrangement(song).render(), True)
            voice.cache_clear()
    if not options.tracks or "fx" in options.tracks:
        from music_fx import effects
        for name, samples in effects():
            encode(options.out, name, samples, False)


if __name__ == "__main__":
    main()
