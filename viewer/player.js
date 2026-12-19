const player = document.querySelector('video');
const control = document.querySelector('footer button:last-child');
const state = document.querySelector('output');

control.onclick = () =>
  document.fullscreenElement
    ? document.exitFullscreen()
    : document.querySelector('main').requestFullscreen();
document.onfullscreenchange = () => {
  control.textContent = document.fullscreenElement
    ? 'Keluar layar penuh'
    : 'Layar penuh';
};
