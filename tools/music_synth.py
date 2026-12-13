from functools import lru_cache

import numpy as np
from scipy import signal

RATE = 32000
TAU = np.pi * 2


def seconds(duration):
    return np.arange(round(duration * RATE)) / RATE


def frequency(note):
    return 440 * 2 ** ((note - 69) / 12)


def phase(hertz):
    return TAU * np.cumsum(hertz) / RATE


def shape(time, attack=0.001, release=0.012):
    return np.minimum(time / attack, 1) * np.minimum((time[-1] - time) / release, 1)


def filter_audio(samples, cutoff, mode="lowpass"):
    return signal.sosfilt(signal.butter(2, cutoff, mode, fs=RATE, output="sos"), samples)


def grain(time, low, high, seed):
    samples = np.random.default_rng(seed).standard_normal(time.size)
    noise = filter_audio(samples, [low, high], "bandpass")
    return noise / np.std(noise)


def stack(angle, weights):
    return sum(weight * np.sin((index + 1) * angle) for index, weight in enumerate(weights) if weight)


def peak(samples):
    return samples / max(0.00001, np.max(np.abs(samples)))


def tone(samples, cutoff, level=0.48):
    filtered = filter_audio(samples, cutoff)
    return filtered * level / max(0.00001, np.std(filtered))


def chip(time, angle, hertz):
    width = np.select([time < 0.019, time < 0.092], [0.125, 0.25], default=0.375)
    harmonics = min(18, int(12500 / hertz))
    pulse = sum(np.sin(np.pi * width * partial) * np.cos(angle * partial) / partial
                for partial in range(1, harmonics + 1))
    volume = np.select([time < 0.021, time < 0.086, time < 0.19], [1.24, 0.94, 0.8], default=0.7)
    return tone(pulse, 6100) * volume * shape(time, 0.0015, 0.021)


@lru_cache(maxsize=512)
def voice(kind, note, duration, slide=0):
    tail = {"wash": 0.16, "bell": 0.11, "pick": 0.045, "bass": 0.009}.get(kind, 0.032)
    time = seconds(duration + tail)
    hertz = frequency(note)
    bend = slide * np.exp(-time * 39)
    vibrato = np.sin(TAU * 5.6 * time) * np.clip((time - 0.085) * 5, 0, 1)

    if kind == "bass":
        angle = phase(hertz * 2 ** ((bend + 0.32 * np.exp(-time * 80)) / 12))
        pluck = np.exp(-time * 19)
        body = stack(angle, [1, 0.56, 0.31, 0.14, 0.16, 0, 0.11])
        string = stack(angle * 2.006, [0.26, 0.16, 0.32, 0.21, 0.08, 0.09])
        sound = np.tanh(body * 1.62 + string * (0.28 + pluck))
        return tone(sound, 2200) * shape(time, 0.002, tail) * (0.8 + 0.35 * pluck)

    if kind in ("drive", "mute"):
        muted = kind == "mute"
        angle = phase(hertz * 2 ** ((bend + 0.55 * np.exp(-time * 59)) / 12))
        bite = np.exp(-time * 34)
        string = stack(angle, [1, 0.48, -0.22, -0.16, 0.19, 0, -0.12, 0.1])
        fifth = stack(angle * 1.498 + 0.3, [0.84, 0.4, -0.32, 0, 0.24, 0.11])
        double = stack(angle * 2.011 + 0.65, [0.69, -0.11, 0.24, 0.13])
        cabinet = np.tanh(2.6 * (string + fifth + double) + bite * grain(time, 1500, 6000, note))
        sound = filter_audio(cabinet, 140, "highpass")
        envelope = np.exp(-time * 9) if muted else 0.65 + 0.35 * np.exp(-time * 6)
        return tone(sound, 2200 if muted else 3700) * shape(time, 0.001, tail) * envelope

    if kind == "wash":
        angle = TAU * hertz * time + 0.18 * np.sin(TAU * 2.7 * time)
        cloud = sum(stack(angle * ratio, [1, 0.46, 0.32, 0.25, 0.14, 0.12])
                    for ratio in (0.995, 1.003, 2.002))
        return tone(cloud, 2100) * shape(time, 0.105, tail)

    if kind == "frost":
        angle = TAU * hertz * time
        glass = np.sin(angle) + 0.72 * np.sin(1.005 * angle) + 0.45 * np.sin(2.68 * angle)
        crackle = grain(time, 2800, 8400, note) * np.exp(-time * 53)
        return (glass * np.exp(-time * 6) + crackle) * shape(time, 0.001, tail)

    if kind == "wind":
        gust = np.sin(np.pi * time / time[-1]) ** 2
        angle = phase(hertz * (0.85 + 0.16 * gust + 0.012 * np.sin(TAU * time * 4)))
        whistle = np.sin(angle) + 0.4 * np.sin(angle * 1.51)
        return (whistle * 0.78 + grain(time, 600, 4900, note) * 0.65) * gust

    if kind == "hatch":
        breath = np.sin(np.pi * time / time[-1]) ** 2
        angle = phase(hertz * (0.72 + 0.37 * breath + 0.08 * np.sin(TAU * 15 * time)))
        throat = np.sin(2 * angle + 3.1 * breath * np.sin(angle * 1.51))
        rasp = grain(time, 220, 1350, note) * (0.5 + 0.5 * np.sin(angle))
        return np.tanh(throat + rasp) * breath

    if kind in ("bell", "pick"):
        angle = TAU * hertz * time
        rate = 6.4 if kind == "bell" else 17
        index = 1.1 * np.exp(-time * 19)
        sound = np.sin(angle + index * np.sin(angle * 2.99))
        sound += 0.38 * np.sin(angle * 2.004 + index * np.sin(angle))
        return sound * shape(time, 0.002, tail) * np.exp(-time * rate)

    angle = phase(hertz * 2 ** ((bend + 0.18 * vibrato) / 12))
    if kind == "chip":
        return chip(time, angle, hertz)
    attack = np.exp(-time * 16)
    if kind == "flare":
        modulation = (0.38 + 0.74 * attack) * np.sin(angle * 2)
        sound = np.tanh(1.45 * np.sin(angle + modulation) + 0.51 * np.sin(2.006 * angle))
    elif kind == "pulse":
        sound = stack(angle, [1, 0.11, 0.34, 0, 0.19, 0, 0.14, 0, 0.1])
        sound += 0.37 * np.sin(2.006 * angle + 0.3)
    elif kind == "reed":
        sound = np.sin(angle + (0.64 + attack) * np.sin(angle * 1.002))
        sound += stack(angle * 0.994, [0.53, 0.14, 0.07, 0.03])
    else:
        sound = stack(angle, [1, 0.45, 0.34, 0.24, 0.21, 0.16, 0.11, 0.08])
        sound += stack(angle * 1.008, [0.68, 0.3, 0.24, 0.17])
        sound += 0.31 * np.sin(angle * 0.5)
    return tone(sound, 4900) * (0.83 + 0.24 * attack) * shape(time, 0.004, tail)


@lru_cache(maxsize=None)
def drum(kind):
    if kind == "kick":
        time = seconds(0.32)
        angle = phase(49 + 119 * np.exp(-time * 32) + 570 * np.exp(-time * 375))
        body = np.sin(angle) + 0.32 * np.sin(2 * angle)
        click = grain(time, 2500, 7000, 314) * np.exp(-time * 280)
        samples = np.tanh(1.75 * body + 0.69 * click) * np.exp(-time * 10)
    elif kind == "snare":
        time = seconds(0.31)
        angle = phase(178 + 157 * np.exp(-time * 51))
        shell = stack(angle, [1.2, 0.21, 0.05]) + 0.44 * np.sin(angle * 1.62)
        snares = grain(time, 1100, 11500, 45) * np.exp(-time * 13)
        room = grain(time, 480, 5500, 855)
        clap = sum(np.where(time >= delay, np.exp((delay - time) * 160), 0)
                   for delay in (0.009, 0.021, 0.029))
        samples = np.tanh(shell * np.exp(-time * 18) + snares * 0.85
                          + room * (0.48 * clap + 0.32 * np.exp(-time * 6)))
    elif kind in ("tom1", "tom2", "tom3"):
        time = seconds(0.33)
        pitch = {"tom1": 167, "tom2": 121, "tom3": 88}[kind]
        angle = phase(pitch * (1 + 0.76 * np.exp(-time * 38)))
        skin = 0.21 * grain(time, 380, 5700, pitch) * np.exp(-time * 43)
        samples = np.tanh(stack(angle, [1.55, 0.48, 0.12]) + skin) * np.exp(-time * 10)
    elif kind == "rail":
        time = seconds(0.12)
        clang = sum(np.sin(TAU * time * hertz) for hertz in (795, 1271, 1670, 2493))
        samples = (clang + grain(time, 1210, 9500, 40)) * np.exp(-time * 54)
    else:
        decay = {"hat": 53, "open": 14, "crash": 3.7, "ride": 9.4}[kind]
        time = seconds(5 / decay)
        wash = grain(time, 5900, 12400, int(113 * decay))
        metal = sum(np.sign(np.sin(time * hertz * TAU))
                    for hertz in (1317, 1728, 2594, 3782, 4820, 5412))
        samples = 0.81 * wash + 0.24 * filter_audio(metal, 4850, "highpass")
        if kind in ("ride", "crash"):
            samples += 0.62 * grain(time, 2500, 7700, 515)
            samples += 0.5 * np.sin(TAU * 3722 * time) * np.exp(-time * 22)
        samples = np.tanh(samples * 0.84) * np.exp(-time * decay)
    return peak(samples * shape(time, 0.0005, 0.024))
