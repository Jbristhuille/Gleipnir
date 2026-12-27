// Browser script. The back link leads to the board, unless the reader came from
// another page of the viewer: it then behaves like the browser's back button.
document.querySelector('.back')?.addEventListener('click', (event) => {
  const plainClick = !event.ctrlKey && !event.metaKey && !event.shiftKey;
  if (plainClick && history.length > 1 && document.referrer.startsWith(`${location.origin}/`)) {
    event.preventDefault();
    history.back();
  }
});
