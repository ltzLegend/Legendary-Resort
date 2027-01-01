'use strict';
(() => {
  const $=id=>document.getElementById(id);
  const host=window.LegendarySetup, token=location.hash.slice(1);
  const box=$('actions');
  let seq=-1, stop=false, question=null, busy=false, failures=0, handoff=false;
  function request(payload){
    return fetch('/session',{method:'POST',mode:'same-origin',credentials:'omit',
      headers:{'Content-Type':'application/json','X-Legendary-Session':token},
      signal:AbortSignal.timeout(3500), cache:'no-store',body:JSON.stringify(payload)
    }).then(r=>{if(!r.ok)throw Error('Unavailable');return r.json()});
  }
  function quiet(){
    $('music').pause();
    $('sound').disabled=true;
    if($('toggle').getAttribute('aria-label')==='Pause tour')$('toggle').click();
  }
  function endView(stage,close){
    stop=true;question=null;quiet();
    box.replaceChildren();box.hidden=true;
    $('textMode').hidden=true;
    host.show(stage);
    if(close)window.close();
  }
  function button(label,fn,kind=''){
    const b=document.createElement('button');
    b.textContent=label;b.className=kind;b.onclick=fn;box.append(b);return b;
  }
  async function answer(value){
    if(!question || busy || !question.allowed.includes(value))return;
    busy=true;
    box.querySelectorAll('button,select').forEach(b=>b.disabled=true);
    try {
      const r=await request({cmd:'select',id:question.id,value});
      if(r.detached){endView('offline',false);return}
    } catch { /* Poll for the authoritative prompt before enabling another answer. */ }
    finally{busy=false;seq=-1}
  }
  function showQuestion(stage,q){
    question=q;
    $('status').classList.toggle('asking',!!q);
    box.hidden=!q;box.replaceChildren();
    if(!q)return;
    for(const id of ['info','gallery'])if($(id).open)$(id).close();
    const opts=Object.entries(q.folders);
    if(opts.length){
      const select=document.createElement('select');
      select.setAttribute('aria-label',stage==='cache'?'Available caches':'Available save folders');
      for(const [key,text] of opts)select.add(new Option(key+' · '+text,key));
      box.append(select);
      button(stage==='cache'?'Check this cache':'Use this save',()=>answer(select.value),'primary');
    }
    if(stage==='source'){
      button('Set up from my game',()=>answer('1'),'primary');
      button('Use a 41Q Drive build',()=>answer('2'));
    }else if(stage==='save'){
      button('Browse for a save',()=>answer('s'),opts.length?'':'primary');
      button('Start without a save',()=>answer('n'));
    }else if(stage==='cache'){
      button('Browse for a cache',()=>answer('s'));
    }else if(stage==='confirm'){
      button('Copy files',()=>answer('y'),'primary');
    }
    button(['confirm','cache'].includes(stage)?'Skip copy':'Cancel setup',()=>answer(''),stage==='cache'?'primary':stage==='confirm'?'':'secondary');
    // Put keyboard focus on the choice group, never submit a default response.
    box.tabIndex=-1;box.focus({preventScroll:true});
  }
  function show(s){
    if(stop || busy || s.seq===seq)return;
    if(s.detached){endView(handoff?'launch':'offline',handoff);return}
    if(!host.show(s.stage,s.data))throw Error('Unknown stage');
    seq=s.seq;
    showQuestion(s.stage,s.question);
    if(s.stage==='launch'){
      handoff=true;quiet();$('phase').textContent='Switch to the game window';
      $('textMode').hidden=true;box.hidden=false;
      button('Close welcome screen',()=>endView('launch',true),'primary');
      setTimeout(()=>{if(!stop && handoff)endView('launch',true)},30000);
    }
    if(s.stage==='error' || s.stage==='ended'){
      handoff=false;
      endView(s.stage,s.stage==='ended');
      box.hidden=false;
      button('Close welcome screen',()=>window.close(),'primary');
    }
  }
  async function poll(){
    if(stop)return;
    if(!busy){
      try {
        const data=await request({cmd:'poll'});
        show(data);failures=0;
      }catch{
        if(++failures>=3){endView(handoff?'launch':'offline',handoff);return}
      }
    }
    if(!stop)setTimeout(poll,document.hidden?900:450);
  }
  $('textMode').onclick=async()=>{
    if(stop || busy)return;
    $('info').close();stop=true;quiet();
    try {await request({cmd:'console'})}catch{}
    endView('offline',true);
  };
  document.addEventListener('keydown',e=>{
    if(!question || busy || e.repeat || e.altKey || e.ctrlKey || e.metaKey ||
       $('gallery').open || $('info').open || e.target.tagName==='SELECT')return;
    const key=e.key.toLowerCase();
    if(question.allowed.includes(key) && key!=='y'){
      e.preventDefault();answer(key);
    }
  });
  if(location.hostname!=='127.0.0.1' || !/^[\w-]{43}$/.test(token)){
    endView('offline',false);return;
  }
  // Scrub the one-use local key from browser history. A reload falls back to text.
  history.replaceState(null,'',location.pathname+location.search);
  poll();
})();
