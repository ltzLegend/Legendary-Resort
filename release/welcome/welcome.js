'use strict';
(() => {
  const $ = id => document.getElementById(id);
  const tour = [
    ['662','Guitar Tower','The illuminated guitar tower and lagoon at night'],
    ['759','Grand Entrance','The covered arrival drive beneath the gold Legendary sign'],
    ['751','Grand Lobby','A view down the marble stairs to the circular lobby bar'],
    ['663','Slot Gallery','Jackpot displays reflected in the black marble floor'],
    ['757','Casino Floor','The tables under gold lights on the main floor'],
    ['755','Blackjack','A hand in progress at the green felt blackjack table'],
    ['666','The Resort','The lagoon, pool deck and blue glass tower in daylight'],
    ['756','Lagoon at Dusk','Palm trees and fountains against a rose sunset'],
    ['750','Midnight Show','Fireworks and illuminated fountains above the pool deck']
  ];
  const params = new URLSearchParams(location.search);
  const reduced = matchMedia('(prefers-reduced-motion: reduce)');
  let running = !reduced.matches && !params.has('paused');
  let slide = 0, timer, currentImage = $('stage').firstElementChild, transition = 0;
  const setIcon = (b, icon) => b.querySelector('use').setAttribute('href','#'+icon);
  const pad = n => String(n).padStart(2,'0');
  const label = (btn, text) => {btn.title = text; btn.setAttribute('aria-label',text)};
  const src = i => 'art/'+tour[i][0]+'.jpg';
  const buttons = tour.map(([,name],i) => {
    const b = document.createElement('button'), image = document.createElement('img');
    label(b,name);
    image.src = src(i); image.alt = '';
    b.append(image);
    b.onclick = () => go(i);
    $('strip').append(b);
    return b;
  });
  function schedule() {
    clearTimeout(timer);
    label($('toggle'),running?'Pause tour':'Play tour');
    setIcon($('toggle'),running?'stop':'play');
    if (running && !document.hidden && !$('gallery').open && !$('info').open)
      timer = setTimeout(() => go(slide+1),12000);
  }
  function go(index) {
    slide = (index+tour.length)%tour.length;
    const target = slide, sequence = ++transition;
    const other = currentImage === $('stage').firstElementChild ? $('stage').lastElementChild : $('stage').firstElementChild;
    if (currentImage.getAttribute('src') !== src(slide)) {
      other.src = src(slide);
      const swap = () => {
        if (transition !== sequence) return;
        currentImage.classList.remove('active');
        other.classList.add('active');
        currentImage = other;
      };
      if (other.complete) swap(); else other.decode().then(swap,()=>{});
    }
    $('location').textContent = tour[target][1];
    $('number').textContent = pad(target+1)+' / '+pad(tour.length);
    buttons.forEach((b,i) => b.setAttribute('aria-current',String(i===target)));
    if ($('gallery').open) showPhoto();
    schedule();
  }
  function showPhoto() {
    $('photo').src=src(slide);
    $('photo').alt=tour[slide][2];
  }
  $('next').onclick=()=>go(slide+1);
  $('previous').onclick=()=>go(slide-1);
  $('toggle').onclick=()=>{running=!running;schedule()};
  $('expand').onclick=()=>{showPhoto();$('gallery').showModal();schedule()};
  $('back').onclick=()=>$('gallery').close();
  $('details').onclick=()=>{$('info').showModal();schedule()};
  $('dismiss').onclick=()=>$('info').close();
  for (const dialog of document.querySelectorAll('dialog')) {
    dialog.onclose = schedule;
    dialog.onclick = e => {
      const box=dialog.getBoundingClientRect();
      if(e.target===dialog && (e.clientX<box.left || e.clientX>box.right || e.clientY<box.top || e.clientY>box.bottom)) dialog.close();
    };
  }
  document.addEventListener('keydown',e=>{
    if ($('info').open || e.target.tagName==='SELECT' || e.altKey || e.metaKey || e.ctrlKey) return;
    if(e.key==='ArrowLeft' || e.key==='ArrowRight') {
      e.preventDefault();
      go(slide+(e.key==='ArrowLeft'?-1:1));
    }
  });
  document.addEventListener('visibilitychange',schedule);
  reduced.addEventListener('change',e=>{if(e.matches){running=false;schedule()}});
  go(Math.min(tour.length,Math.max(1,parseInt(params.get('photo'),10)||1))-1);

  const music=$('music'), sound=$('sound');
  music.volume=.45;
  const updateSound=()=>{
    sound.setAttribute('aria-pressed',String(!music.paused));
    sound.setAttribute('aria-label',music.paused?'Play Cadence':'Pause Cadence');
    setIcon(sound,music.paused?'mute':'speaker');
    sound.querySelector('span').textContent=music.paused?'Music off':'Cadence';
  };
  music.onplay=music.onpause=updateSound;
  sound.onclick=async()=>{
    if(!music.paused) {music.pause();updateSound();return}
    try {await music.play();updateSound()} catch {
      sound.querySelector('span').textContent='Music unavailable';
      label(sound,'Music unavailable');
      sound.disabled=true;
    }
  };

  const stages={
    start:['Getting ready','We’re checking this PC for an existing installation. Leave the text window open throughout setup and play.'],
    waiting:['Connecting to setup','Keep the text window open. If this screen closes, continue there.'],
    source:['Your first visit','Allow about an hour for a first visit. Have your game, Vodka Continued and 30 GB free, plus extra space for optional graphics files.', 'input'],
    playerFolder:['Choose Vodka Continued','In the folder window, select the folder containing vodka-continued.exe. Use Alt + Tab if the window is behind this one.', 'input'],
    gameFolder:['Choose the game folder','In the folder window, choose the folder containing game_scarlett_master.exe. Use Alt + Tab if needed.', 'input'],
    oldFolder:['Choose your 41Q folder','In the folder window, select the prepared 41Q Drive folder containing App and Local. Use Alt + Tab if needed.', 'input'],
    saveFolder:['Choose a save folder','In the folder window, select your data or saves folder. Use Alt + Tab if needed.', 'input'],
    cacheFolder:['Choose your cache','Select the cache folder with shaders and pipelines in the folder window. Use Alt + Tab if needed.', 'input'],
    check:['Checking files','We’re checking your files before preparing a separate copy. Watch for a folder window.'],
    world:['Preparing the world','We’re assembling the resort from your local files.'],
    materials:['Building materials','We’re preparing the surfaces and finishes throughout the resort. Each set can take a few minutes.'],
    local:['Preparing your copy','The base files are ready. Keep the Local folder on this PC for your next visit.'],
    maps:['Building the map','We’re putting the resort map together from your local files.'],
    art:['Adding artwork','We’re checking the resort’s signs, artwork and custom finishes. This can take a few minutes.'],
    models:['Furnishing the resort','We’re preparing the rooms, furniture and pool deck.'],
    plugins:['Checking activities','We’re checking the components for the tables, shops and venues.'],
    sounds:['Setting the mood','We’re preparing the music and sounds of the resort.'],
    save:['Choose a save','Check the folder and date. Choose progress past the opening, or browse to the data folder you normally play from. Only a copy is used.', 'input'],
    cache:['Reuse graphics files?','Skip this if unsure. Copying can take 15 minutes or more, and the game can still prepare shaders. Only reuse files from this PC with the same settings.', 'input'],
    scan:['Checking graphics files','We’re looking for files to reuse. Large folders may take a minute.'],
    confirm:['Copy graphics files?','Copy missing files from this PC or let the game prepare its own shaders.', 'input'],
    copy:['Copying graphics files','The game may start a second progress bar at zero while it prepares shaders.'],
    skipped:['Using local graphics','The optional import stopped. The game can still prepare its own shaders.'],
    working:['Getting ready','We’re preparing the next step.'],
    finish:['Finishing setup','The game will open in a separate window. Keep the launcher running.'],
    launch:['Welcome to Legendary','At the first screen, press A or briefly hold Shift. The game may show a new shader counter starting at zero. Once you can move, press F7 twice to reach the lobby.', 'launch'],
    error:['Setup stopped','The text window shows what went wrong. Check it before trying again.', 'error'],
    ended:['Session ended','Check the text window for the session summary.', 'ended'],
    offline:['Continue in text mode','Return to the Legendary Resort text window. Leave that window open while you play.', 'ended']
  };
  const fmt=n=>n.toLocaleString('en-US');
  let previous='',record=[],capacity={};
  let samplesAt=[];
  function remaining(done,total) {
    if (done===total || !done) return '';

    const now=performance.now(), last=samplesAt.at(-1);
    if (last && (last.total!==total || last.done>done)) samplesAt=[];
    if(!samplesAt.length || samplesAt.at(-1).done!==done) samplesAt.push({time:now,done,total});
    while(samplesAt.length && samplesAt[0].time<now-120000) samplesAt.shift();
    const first=samplesAt[0], dt=now-first.time, delta=done-first.done;
    if(samplesAt.length<4 || dt<30000 || delta<=0) return '';
    const minutes=(total-done)*dt/(60000*delta);
    if(minutes<1) return 'Under a minute left for this step';
    return 'About '+Math.round(minutes)+' min left for this step';
  }
  function draw(key,data={}) {
    if(!Object.hasOwn(stages,key)) return false;
    const [title,description,type]=stages[key];
    const {done,total,current,space,free}=data;
    if(Number.isFinite(space) && space>=0) capacity.space=space;
    if(Number.isFinite(free) && free>=0) capacity.free=free;
    const valid=Number.isSafeInteger(total) && total>0;
    const known=valid && Number.isSafeInteger(done) && done>=0 && done<=total;
    const materials=key==='materials' && valid && Number.isInteger(current) && current>0 && current<=total;
    const count=known?fmt(done)+' of '+fmt(total)+' files':materials?'Material set '+current+' of '+total:'';
    const percent=known?Math.min(done===total?100:99,Math.round(done*100/total)):0;
    if(key!=='copy' || !known || previous!==key) samplesAt=[];
    const eta=key==='copy' && known ? remaining(done,total) : '';
    $('eta').textContent=eta;
    $('eta').hidden=!eta;
    $('explainer').textContent='Keep the original text window open during setup and play. If you close this welcome window, answer any remaining questions in the text window.';
    if(type && previous!==key) {
      if ($('info').open) $('info').close();
      if ($('gallery').open) $('gallery').close();
    }
    $('phase').textContent=key==='launch'?'Game launch':type==='error'?'Check setup':'Resort setup';
    if(previous!==key) {
      previous=key;
      $('title').textContent=title;
      record.push('');
      if(record.length>4) record.shift();
    }
    $('message').textContent=key==='confirm' && valid && capacity.space!=null ?
      'Copying '+fmt(total)+' files needs '+capacity.space.toFixed(2)+' GiB. You have '+capacity.free.toFixed(2)+' GiB free. The game may still need to compile shaders.' : description;
    $('stepText').textContent=count||title;
    $('meter').hidden=!!type;
    $('files').textContent=count||'Working on this step…';
    $('percent').textContent=known?(percent===0 && done>0?'<1':percent)+'%':'';
    const track=$('progress');
    track.classList.toggle('pending',!known);
    track.classList.toggle('zero',known && !done);
    if(known) {
      $('fill').style.width=(done*100/total)+'%';
      track.setAttribute('aria-valuenow',String(percent));
      track.setAttribute('aria-valuetext',count);
    } else {
      $('fill').style.removeProperty('width');
      track.removeAttribute('aria-valuenow');
      track.removeAttribute('aria-valuetext');
    }
    for(const [id,n] of [['size',capacity.space],['free',capacity.free]]) {
      $(id+'Row').hidden=n==null || !['scan','confirm','copy'].includes(key);
      $(id).textContent=n==null?'':n.toFixed(2)+' GiB';
    }
    record[record.length-1]=title+(count?' · '+count:'');
    $('history').replaceChildren(...record.map(item=>{
      const li=document.createElement('li');li.textContent=item;return li;
    }));
    return true;
  }
  window.LegendarySetup=Object.freeze({show:draw});
  draw('waiting');
})();
