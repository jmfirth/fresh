// Native tab bar.
// (web-ui/js — concatenated in filename order into the page's single
// <script> by crates/fresh-editor/build.rs; all files share one scope.)
// ---- native tab bar -----------------------------------------------------
function tabBarEl(p){
  const panel=p.tabPresentation==="bottomPanel";
  const bar=div("region tabbar"+(panel?" bottom-panel":"")+(p.tabFocused?" focused":"")+(p.bottomPanelBoundaryFocused?" boundary-focused":"")); place(bar,p.tabBar);
  for(const t of p.tabs){
    const el=div("tab"+(t.active?" active":"")+(t.modified?" modified":""));
    if(t.rect){ const c=rectCell(t.rect);
      el.onmousedown=e=>{ if(e.target.classList.contains("x")) return; e.preventDefault(); e.stopPropagation(); sendMouse({kind:"down",button:btn(e),col:c.col,row:c.row}); }; }
    const name=document.createElement("span"); name.className="name"; name.textContent=t.label; el.appendChild(name);
    const dot=document.createElement("span"); dot.className="dot"; el.appendChild(dot);
    const x=document.createElement("span"); x.className="x"; x.textContent="×";
    if(t.closeRect){ const cc=rectCell(t.closeRect);
      x.onmousedown=e=>{ e.preventDefault(); e.stopPropagation(); sendMouse({kind:"down",button:"left",col:cc.col,row:cc.row}); }; }
    el.appendChild(x);
    bar.appendChild(el);
  }
  // The core publishes these exact terminal-cell rects. Keep the controls
  // absolutely pinned inside the same one-row bar instead of deriving a web
  // toolbar from tab count or pixel width.
  if(panel && p.bottomPanelActions){
    const addAction=(kind,label,rect)=>{
      if(!rect) return;
      const a=div("bottom-panel-action "+kind); a.textContent=label;
      a.style.left=px(rect.x-p.tabBar.x,CW)+"px";
      a.style.top=px(rect.y-p.tabBar.y,CH)+"px";
      a.style.width=px(rect.w,CW)+"px";
      a.style.height=px(rect.h,CH)+"px";
      const cell=rectCell(rect);
      a.onmousedown=e=>{ e.preventDefault(); e.stopPropagation(); sendMouse({kind:"down",button:btn(e),col:cell.col,row:cell.row}); };
      bar.appendChild(a);
    };
    addAction("new-terminal","+",p.bottomPanelActions.newTerminal);
    addAction("collapse","▾",p.bottomPanelActions.collapse);
  }
  return bar;
}
