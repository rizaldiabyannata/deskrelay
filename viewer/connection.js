async function connect(
  offer,
  label = 'Lokal',
  ended = () => {},
  live = () => {},
) {
  const peer = new RTCPeerConnection({ iceServers: [] });
  let last;
  let nextRequest = 0;
  let decoded = 0;
  let previous;
  let frameCallback;
  let offset;
  let mediaTime;
  let behind = false;
  // Selisih laju presentasi terhadap waktu lokal, bukan latensi kamera.
  function presented(now, frame) {
    if (closed) return;
    const current = now - frame.mediaTime * 1000;
    if (offset == null || frame.mediaTime < mediaTime) offset = current;
    mediaTime = frame.mediaTime;
    offset = Math.min(offset, current);
    behind = current - offset > (behind ? 500 : 1000);
    frameCallback = player.requestVideoFrameCallback(presented);
  }
  let requests = 0;
  let timer;
  let closed = false;
  window.endMedia = close;
  function close() {
    if (closed) return;
    closed = true;
    clearInterval(timer);
    if (frameCallback != null) player.cancelVideoFrameCallback(frameCallback);
    window.removeEventListener('pagehide', close);
    player.style.visibility = 'hidden';
    player.srcObject = null;
    state.textContent = 'Sesi berakhir';
    peer.close();
    window.showMetrics?.(metrics());
    ended();
  }
  window.addEventListener('pagehide', close, { once: true });
  peer.onconnectionstatechange = () => {
    if (['failed', 'disconnected'].includes(peer.connectionState)) close();
  };
  peer.ontrack = ({ track }) => {
    if (closed) return;
    player.srcObject = new MediaStream([track]);
    track.onended = close;
    frameCallback = player.requestVideoFrameCallback?.(presented);
    timer = setInterval(async () => {
      const report = await peer.getStats();
      if (closed) return;
      let sample = metrics();
      for (const item of report.values()) {
        if (item.type !== 'inbound-rtp' || item.kind !== 'video') continue;
        const transport = report.get(item.transportId);
        sample = metrics(item, previous, report.get(transport?.selectedCandidatePairId));
        previous = item;
        if (item.framesDecoded < decoded) decoded = 0;
        if (!item.framesDecoded) continue;
        if (!behind && item.framesDecoded > decoded) {
          last = performance.now();
          if (!decoded) live();
          decoded = item.framesDecoded;
          player.style.visibility = 'visible';
          state.textContent =
            label + ' · ' + item.frameWidth + ' × ' + item.frameHeight;
        }
        window.stats = {
          decoded,
          requests,
          keys: item.keyFramesDecoded,
          dtls: transport?.dtlsState,
          srtp: transport?.srtpCipher,
          width: item.frameWidth,
          height: item.frameHeight,
          codec: report.get(item.codecId)?.mimeType,
        };
      }
      // Desktop diam bisa berhenti mengirim frame. Minta pembaruan dulu.
      const now = performance.now();
      if (last != null) {
        const idle = now - last;
        if (behind || idle >= 1800) {
          player.style.visibility = 'hidden';
          state.textContent = 'Memulihkan gambar…';
        }
        if (idle >= 600 && now >= nextRequest) {
          nextRequest = now + 1000;
          requests++;
          await window.requestFrame();
          if (closed) return;
        }
      }
      window.showMetrics?.(sample);
    }, 200);
  };
  await peer.setRemoteDescription({ type: 'offer', sdp: offer });
  await peer.setLocalDescription(await peer.createAnswer());
  if (peer.iceGatheringState !== 'complete') {
    await new Promise((resolve, reject) => {
      const timeout = setTimeout(
        () => reject(Error('Timeout ICE lokal')),
        5000,
      );
      peer.onicegatheringstatechange = () => {
        if (peer.iceGatheringState === 'complete') {
          clearTimeout(timeout);
          resolve();
        }
      };
    });
  }
  return peer.localDescription.sdp;
}

function metrics(item = {}, previous, pair) {
  const data = { version: 1 };
  const valid = (n) => Number.isFinite(n) && n >= 0;
  function add(key, value) {
    if (valid(value)) data[key] = Math.round(value * 10) / 10;
  }
  function delta(key) {
    const a = previous?.[key], b = item[key];
    return previous?.id === item.id && valid(a) && valid(b) && b >= a
      ? b - a : NaN;
  }
  add('width', item.frameWidth);
  add('height', item.frameHeight);
  if (valid(pair?.currentRoundTripTime)) add('rttMs', pair.currentRoundTripTime * 1000);
  add('decodeFps', delta('framesDecoded') * 1000 / delta('timestamp'));
  add('bufferMs', delta('jitterBufferDelay') * 1000 / delta('jitterBufferEmittedCount'));
  return data;
}
