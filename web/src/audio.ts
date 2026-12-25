import captureUrl from "./capture.js?url&no-inline";

export class TunerAudio {
  private context?: AudioContext;
  private stream?: MediaStream;
  private capture?: AudioWorkletNode;

  stop() {
    if (this.capture) {
      this.capture.port.onmessage = null;
      this.capture.disconnect();
      this.capture = undefined;
    }
    this.stream?.getTracks().forEach((track) => track.stop());
    this.stream = undefined;
    if (this.context) {
      void this.context.close().catch(() => {});
      this.context = undefined;
    }
  }

  async listen(
    ready: () => void,
    samples: (rate: number, pcm: Float32Array) => void,
    lost: () => void,
  ) {
    if (!navigator.mediaDevices?.getUserMedia) {
      throw new Error("Microphone access requires HTTPS or localhost.");
    }
    const context = this.open();
    try {
      // Keep communication DSP from suppressing sustained notes or changing their balance.
      const stream = await navigator.mediaDevices.getUserMedia({
        audio: { channelCount: 1, echoCancellation: false, noiseSuppression: false, autoGainControl: false },
      });
      if (this.context !== context) {
        stream.getTracks().forEach((track) => track.stop());
        return;
      }
      this.stream = stream;
      stream.getAudioTracks().forEach((track) => track.addEventListener("ended", () => {
        if (this.context === context) lost();
      }, { once: true }));
      await context.audioWorklet.addModule(captureUrl);
      if (this.context !== context) return;
      const source = context.createMediaStreamSource(stream);
      const worklet = new AudioWorkletNode(context, "tuner-capture", { outputChannelCount: [1] });
      this.capture = worklet;
      worklet.port.onmessage = ({ data }: MessageEvent<Float32Array>) => {
        if (this.context === context) samples(context.sampleRate, data);
      };
      worklet.onprocessorerror = () => {
        if (this.context === context) lost();
      };
      const silent = context.createGain();
      silent.gain.value = 0;
      ready();
      source.connect(worklet).connect(silent).connect(context.destination);
    } catch (error) {
      if (this.context === context) {
        this.stop();
        throw error;
      }
    }
  }

  async play(hz: number) {
    const context = this.open();
    await context.resume();
    if (this.context !== context) return;
    const tone = context.createOscillator();
    const gain = context.createGain();
    tone.frequency.value = hz;
    gain.gain.setValueAtTime(0, context.currentTime);
    gain.gain.linearRampToValueAtTime(0.18, context.currentTime + 0.02);
    tone.connect(gain).connect(context.destination);
    tone.start();
  }

  private open() {
    this.stop();
    const context = new AudioContext();
    this.context = context;
    void context.resume().catch(() => {});
    return context;
  }
}
