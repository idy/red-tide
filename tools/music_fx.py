import numpy as np

from music_score import SONGS
from music_synth import RATE, TAU, drum, filter_audio, grain, peak, phase, seconds, shape, stack, voice


def sweep(duration, start, end, decay, curve=3.0, harmonics=(1, 0.36, 0.18), attack=0.001):
    time = seconds(duration)
    progress = (1 - time / duration) ** curve
    angle = phase(end + (start - end) * progress)
    wave = stack(angle, harmonics)
    return wave * shape(time, attack, min(0.03, duration * 0.18)) * np.exp(-time * decay)


def dust(duration, low, high, decay, seed, attack=0.001):
    time = seconds(duration)
    sound = grain(time, low, high, seed)
    return sound * shape(time, attack, min(0.055, duration * 0.22)) * np.exp(-time * decay)


def combine(*layers):
    frames = max(round(offset * RATE) + len(samples) for offset, level, samples in layers)
    sound = np.zeros(frames)
    for offset, level, samples in layers:
        start = round(offset * RATE)
        sound[start:start + len(samples)] += samples * level
    return sound


def chime(notes, spacing, length):
    return combine(*[(index * spacing, 1.0, voice("bell", note, length))
                     for index, note in enumerate(notes)])


def sparkle(notes, spacing):
    return combine(*[(index * spacing, 1.0, voice("chip", note, spacing * 0.58))
                     for index, note in enumerate(notes)])


def stage_start():
    train = next(song for song in SONGS if song.name == "train")
    step = 15 / train.bpm
    layers = [
        (0, 0.92, drum("kick")),
        (0, 0.26, drum("crash")),
        (0, 0.52, voice("drive", 52, step * 3.4)),
        (0, 0.5, voice("bass", 40, step * 3.4)),
        (step * 4, 0.7, drum("kick")),
        (step * 4, 0.45, voice("drive", 47, step * 3.3)),
        (step * 4, 0.55, voice("bass", 35, step * 3.3)),
        (step * 5, 0.44, drum("tom1")),
        (step * 6, 0.52, drum("tom2")),
        (step * 7, 0.62, drum("snare")),
    ]
    for beat, note, lower, length in (
        (0, 71, 67, 1.45), (2, 76, 71, 0.65), (3, 79, 76, 2.35),
        (6, 78, 75, 0.68), (7, 75, 71, 0.7),
    ):
        layers.extend([
            (beat * step, 0.77, voice("chip", note, length * step)),
            (beat * step, 0.37, voice("pulse", lower, length * step)),
            (beat * step, 0.33, drum("snare")),
        ])
    time = seconds(8 * step)
    mix = filter_audio(combine(*layers)[:len(time)], 38, "highpass")
    mix = np.tanh(mix * 0.46) * shape(time, 0.0006, 0.012)
    return mix * (0.215 / np.std(mix))


def effects():
    sounds = {
        "select": combine(
            (0, 0.3, dust(0.019, 1100, 4500, 90, 8)),
            (0, 0.8, sweep(0.062, 640, 880, 32)),
            (0.024, 0.36, sweep(0.055, 1240, 1320, 30))),
        "confirm": combine(
            (0, 0.6, sweep(0.095, 315, 147, 26)),
            (0, 1.0, chime((74, 81, 86), 0.051, 0.14)),
            (0.102, 0.43, voice("pulse", 74, 0.095))),
        "shot": combine(
            (0, 0.47, dust(0.046, 2300, 9200, 97, 14)),
            (0, 0.84, sweep(0.156, 740, 88, 24, 23)),
            (0.003, 0.41, dust(0.14, 420, 4150, 33, 32)),
            (0.007, 0.56, sweep(0.078, 1420, 220, 41, 3, (1, 0, 0.2))),
            (0.033, 0.18, dust(0.11, 800, 3700, 43, 34))),
        "hit": combine(
            (0, 0.42, dust(0.037, 2100, 9700, 91, 13)),
            (0, 0.93, sweep(0.044, 3030, 1046, 61, 8, (1, 0.15, 0.3))),
            (0.002, 0.78, sweep(0.067, 692, 191, 39, 6)),
            (0.016, 0.25, dust(0.03, 2700, 8800, 89, 312)),
            (0.017, 0.78, sweep(0.058, 1120, 1760, 47, 12, (1, 0.13))),
            (0.017, 0.4, sweep(0.064, 2720, 2640, 51))),
        "blast": combine(
            (0, 0.67, dust(0.155, 950, 9600, 36, 511)),
            (0.003, 1.23, sweep(0.54, 354, 46, 7, 29)),
            (0.014, 0.63, dust(0.68, 64, 1900, 7.5, 512)),
            (0.07, 0.49, dust(0.41, 164, 3500, 11, 513)),
            (0.11, 0.65, sweep(0.45, 125, 41, 9, 7)),
            (0.18, 0.28, dust(0.27, 690, 6200, 19, 514)),
            (0.29, 0.21, dust(0.46, 72, 730, 6, 515))),
        "hurt": combine(
            (0, 0.52, dust(0.186, 250, 3800, 17, 844)),
            (0, 0.9, sweep(0.29, 420, 72, 6, 2, (1, 0.55, 0.42, 0.23, 0.16))),
            (0.044, 0.76, sweep(0.32, 337, 59, 7, 2)),
            (0.105, 0.38, dust(0.2, 440, 1520, 13, 846))),
        "jump": combine(
            (0, 0.65, sweep(0.112, 169, 57, 28)),
            (0, 0.66, sweep(0.258, 250, 920, 8, 1.5, (1, 0.3, 0, 0.12), 0.012)),
            (0.024, 0.19, dust(0.22, 1300, 4500, 12, 102, 0.051))),
        "pickup": combine(
            (0, 0.52, sweep(0.103, 264, 110, 32)),
            (0, 1.12, sparkle((64, 71, 76, 80, 83, 88), 0.039)),
            (0.078, 0.43, chime((76, 80, 83, 88), 0.039, 0.12)),
            (0.246, 0.86, sparkle((83, 88), 0.047)),
            (0.293, 0.8, voice("pulse", 76, 0.105)),
            (0.293, 0.46, voice("bell", 88, 0.19))),
        "drop": combine(
            (0, 0.21, dust(0.19, 1900, 7200, 12, 600)),
            (0, 0.75, sparkle((83, 79, 76), 0.043)),
            (0.043, 0.61, chime((79, 76, 71), 0.043, 0.12)),
            (0.135, 0.5, sweep(0.1, 294, 141, 21))),
        "revive": combine(
            (0, 0.64, drum("kick")),
            (0, 0.48, sweep(0.32, 150, 675, 5, 1.45)),
            (0, 0.93, sparkle((59, 64, 68, 71, 76), 0.043)),
            (0.086, 0.47, chime((68, 71, 76), 0.043, 0.18)),
            (0.273, 0.97, sparkle((71, 68), 0.062)),
            (0.397, 1.02, voice("chip", 80, 0.24)),
            (0.397, 0.76, voice("pulse", 76, 0.23)),
            (0.397, 0.56, voice("bell", 88, 0.32)),
            (0.397, 0.59, drum("snare"))),
        "rapid": combine(
            (0, 0.55, dust(0.034, 2600, 9700, 89, 91)),
            (0, 0.96, sweep(0.092, 1090, 139, 37, 14, (1, 0.49, 0, 0.28))),
            (0.003, 0.47, dust(0.066, 510, 4300, 53, 92)),
            (0.018, 0.54, sweep(0.044, 1550, 328, 62, 5))),
        "laser": combine(
            (0, 0.28, dust(0.063, 1900, 8100, 51, 292)),
            (0, 0.73, sweep(0.117, 252, 77, 23, 9)),
            (0, 0.95, sweep(0.196, 1620, 178, 14, 4, (1, 0.09, 0.23))),
            (0.011, 0.48, sweep(0.185, 1648, 242, 17, 4, (1, 0, 0.16))),
            (0.052, 0.24, sweep(0.16, 925, 185, 18, 3))),
        "spread": combine(
            (0, 0.52, dust(0.063, 1270, 9400, 71, 642)),
            (0, 0.92, sweep(0.21, 510, 68, 17, 19)),
            (0.004, 0.54, dust(0.179, 172, 3110, 19, 643)),
            (0.006, 0.59, sweep(0.108, 1060, 211, 28, 5)),
            (0.013, 0.51, sweep(0.114, 1680, 324, 29, 5)),
            (0.029, 0.36, dust(0.124, 530, 6850, 36, 644))),
        "warning": combine(
            (0, 0.84, sweep(0.117, 803, 935, 4, 5, (1, 0.21, 0.19))),
            (0.147, 0.87, sweep(0.132, 947, 1247, 4, 5, (1, 0.21, 0.19))),
            (0.147, 0.52, sweep(0.16, 473, 624, 8, 5))),
        "dash": combine(
            (0, 0.64, sweep(0.144, 875, 91, 20, 6)),
            (0, 0.44, dust(0.21, 510, 6100, 21, 279, 0.024)),
            (0.02, 0.49, sweep(0.17, 99, 440, 13, 0.61)),
            (0.057, 0.31, dust(0.17, 220, 1800, 16, 153))),
    }

    time = seconds(1.28)
    rumble = np.tanh(stack(phase(54 + 88 * time ** 2), (1, 0.72, 0.42, 0.18, 0.26)))
    pulse = 0.68 + 0.32 * np.sin(TAU * (3 * time + 4.5 * time ** 2))
    sounds["rise"] = combine(
        (0, 0.81, rumble * pulse * shape(time, 0.13, 0.18)),
        (0, 0.67, sweep(0.37, 208, 61, 8)),
        (0, 0.37, dust(1.18, 350, 7400, 0.23, 120, 1.12)),
        (0.34, 0.53, sweep(0.78, 150, 690, 0.43, 0.48, attack=0.71)),
        (1.086, 1.24, drum("kick")),
        (1.086, 0.52, dust(0.48, 80, 2560, 7, 124)))
    sounds["win"] = combine(
        (0, 0.9, drum("kick")),
        (0, 0.35, drum("crash")),
        (0, 0.98, chime((65, 69, 72, 77, 81), 0.086, 0.22)),
        (0.258, 0.7, voice("saw", 69, 0.147)),
        (0.45, 0.85, voice("saw", 72, 0.151)),
        (0.63, 0.72, voice("saw", 77, 0.35)),
        (0.63, 0.52, voice("reed", 69, 0.35)),
        (0.63, 0.6, voice("bell", 84, 0.55)),
        (0.63, 0.59, drum("snare")))
    sounds["lost"] = combine(
        (0, 1.0, drum("tom1")),
        (0, 0.95, voice("reed", 69, 0.155)),
        (0.164, 0.95, voice("reed", 65, 0.155)),
        (0.328, 0.96, voice("reed", 64, 0.188)),
        (0.52, 0.82, voice("reed", 62, 0.38, 2)),
        (0.52, 1.0, drum("tom3")),
        (0.52, 0.75, sweep(0.72, 150, 60, 3, 0.8)))
    for name, samples in sounds.items():
        filtered = filter_audio(samples, 43, "highpass")
        limited = np.tanh(peak(filtered) * 2.05)
        yield name, peak(limited * shape(seconds(len(samples) / RATE), 0.0006, 0.019)) * 0.76
    yield "stage_start", stage_start()
