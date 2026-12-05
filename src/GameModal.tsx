import {useEffect,useRef,type ReactNode} from 'react';
import {X,Map} from 'lucide-react';
export function GameModal({title,close,children,appearance}:{title:string;close:()=>void;children:ReactNode;appearance?:'army'|'peace'}) {
  const dialog=useRef<HTMLElement>(null);
  const closeRef=useRef(close);closeRef.current=close;
  useEffect(()=>{
    const before=document.activeElement as HTMLElement|null;
    const el=dialog.current;el?.focus();
    const key=(event:KeyboardEvent)=>{
      if(event.key==='Escape'){event.preventDefault();event.stopPropagation();closeRef.current();}
      if(event.key==='Tab'&&el){const focusable=Array.from(el.querySelectorAll<HTMLElement>('button:not(:disabled),input:not(:disabled),select:not(:disabled),textarea:not(:disabled),a[href],[tabindex="0"]')).filter(n=>n.getClientRects().length>0);const first=focusable[0],last=focusable.at(-1);if(!first){event.preventDefault();return;}if(event.shiftKey&&(document.activeElement===first||document.activeElement===el)){event.preventDefault();last?.focus();}else if(!event.shiftKey&&(document.activeElement===last||document.activeElement===el)){event.preventDefault();first.focus();}}
    };
    window.addEventListener('keydown',key,true);
    return()=>{window.removeEventListener('keydown',key,true);if(before?.getClientRects().length)before.focus();else before?.closest('.dock-item')?.querySelector<HTMLButtonElement>('button')?.focus();};
  },[]);
  return <div className={`game-modal-shade${appearance==='army'?' army-modal-shade':''}`} onMouseDown={event=>{if(event.target===event.currentTarget)close();}}><section ref={dialog} tabIndex={-1} className={`game-management-modal${appearance==='army'?' army-management-modal':''}`} role="dialog" aria-modal="true" aria-label={title}><div className="management-title"><span><Map size={17}/>{appearance==='peace'?'DIPLOMATIE':'GOUVERNEMENT'} <i/> {title}</span><button onClick={close} aria-label="Fermer et revenir à la carte"><X size={20}/></button></div><div className="management-scroll">{children}</div></section></div>;
}
