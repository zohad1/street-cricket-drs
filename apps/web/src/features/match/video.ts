/** Calls back for each picture of a video, with its time in the film. */
export function eachPicture(
  video: HTMLVideoElement,
  seen: (time: number) => void,
): { stop: () => void } {
  let turn = 0;
  const next = () => {
    turn = video.requestVideoFrameCallback((_, { captureTime, mediaTime }) => {
      // A camera says when the light came in. That is better than when the picture arrived.
      seen(video.srcObject && captureTime ? captureTime / 1000 : mediaTime);
      next();
    });
  };
  next();
  return { stop: () => video.cancelVideoFrameCallback(turn) };
}

/** The picture that the video shows now. */
export function pictureOf(video: HTMLVideoElement): Promise<ImageBitmap> | VideoFrame {
  return 'VideoFrame' in window ? new VideoFrame(video) : createImageBitmap(video);
}

export async function openCamera(): Promise<MediaStream> {
  return navigator.mediaDevices.getUserMedia({
    audio: false,
    video: {
      facingMode: { ideal: 'environment' },
      width: { ideal: 1920 },
      height: { ideal: 1080 },
      frameRate: { ideal: 60 },
    },
  });
}

export const seconds = (time: number) => new Promise((done) => setTimeout(done, time * 1000));
