import { expect, test } from "bun:test";
import { count, duration, length, mass, minutes, pace, percent, rate, scaleBar, settings, spokenTime, timecode } from "./format";

test("amounts read as words once they are large", () => {
  expect(count(1)).toBe("1");
  expect(count(6561)).toBe("6,561");
  expect(count(531441)).toBe("531,441");
  expect(count(4782969)).toBe("4.8 million");
  expect(count(3486784401)).toBe("3.5 billion");
  expect(count(2.54e12)).toBe("2.5 trillion");
  expect(count(1.1e15)).toBe("1.1 million billion");
  expect(count(5.2e28)).toBe("52 billion billion billion");
});

test("lengths run from metres to less than a nanometre", () => {
  expect(length(6.4)).toBe("6.4 m");
  expect(length(0.237)).toBe("24 cm");
  expect(length(0.0021)).toBe("2.1 mm");
  expect(length(1e-6)).toBe("1 micron");
  expect(length(4.01e-6)).toBe("4 microns");
  expect(length(5e-8)).toBe("50 nanometres");
  expect(length(2e-10)).toBe("0.2 nanometres");
});

test("scale bars are round and fit their room", () => {
  for (let exponent = -11; exponent < 2; exponent += 0.07) {
    const metresPerPixel = 10 ** exponent / 100;
    const { pixels, label } = scaleBar(metresPerPixel, 100);
    expect(pixels).toBeGreaterThan(39);
    expect(pixels).toBeLessThanOrEqual(100.001);
    expect(label).toMatch(/^0?\.?0*[125]0{0,2} /);
  }
});

test("the clock is described from the viewer's side", () => {
  expect(pace(1)).toBe("real time");
  expect(pace(1.5)).toBe("1.5 times real time");
  expect(pace(1.25)).toBe("1.25 times real time");
  expect(pace(7.49)).toBe(pace(7.5));
  expect(pace(1 / 27)).toBe("slowed 27 times");
  expect(pace(1 / 1594323)).toBe("slowed 1.6 million times");
  expect(pace(-1 / 27)).toBe("backwards, slowed 27 times");
});

test("rates, times and masses", () => {
  expect(rate(0.225)).toBe("one cycle every 4.4 seconds");
  expect(rate(164.025)).toBe("160 cycles a second");
  expect(rate(1e7)).toBe("10 million cycles a second");
  expect(duration(45)).toBe("45 seconds");
  expect(duration(125)).toBe("2 minutes 5 seconds");
  expect(duration(86400)).toBe("24 hours");
  expect(duration(9.6 * 86400)).toBe("9.6 days");
  expect(duration(3.9e14 * 365.25 * 86400)).toBe("390 trillion years");
  expect(mass(1053.2)).toBe("1,050 kg");
  expect(mass(0.0123)).toBe("12 g");
  expect(percent(0.05)).toBe("5 %");
  expect(timecode(84.9)).toBe("1:24");
  expect(spokenTime(61)).toBe("1 minute 1 second");
});

test("the length of the tour is told to half a minute", () => {
  expect(minutes(20)).toBe("½ minute");
  expect(minutes(62)).toBe("1 minute");
  expect(minutes(88)).toBe("1½ minutes");
  expect(minutes(480)).toBe("8 minutes");
  expect(minutes(750.8)).toBe("12½ minutes");
});

test("settings say only what differs from the usual view", () => {
  expect(settings({ t: 389.4, yaw: 0.2549, pitch: 0, distance: 1, x: -0.001, y: 0.17, z: 0 })).toBe("t=389.4 yaw=0.25 y=0.17");
  expect(settings({ play: "car", way: "201", zoom: 3, yaw: 0, pitch: 0, distance: 0.4 })).toBe("play=car way=201 zoom=3 distance=0.4");
});
