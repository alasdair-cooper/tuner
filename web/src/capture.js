/* Web Audio worklet globals are provided by the browser. */
class TunerCapture extends AudioWorkletProcessor {
  constructor() {
    super();
    this.batch = new Float32Array(Math.round(sampleRate * 0.04));
    this.used = 0;
  }

  process(inputs) {
    const channel = inputs[0]?.[0];
    if (!channel) return true;
    for (const sample of channel) {
      this.batch[this.used++] = sample;
      if (this.used === this.batch.length) {
        this.port.postMessage(this.batch, [this.batch.buffer]);
        this.batch = new Float32Array(Math.round(sampleRate * 0.04));
        this.used = 0;
      }
    }
    return true;
  }
}

registerProcessor("tuner-capture", TunerCapture);
