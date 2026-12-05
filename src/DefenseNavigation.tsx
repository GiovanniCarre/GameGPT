export const defensePages=[['forces','Armée'],['equipment','Arsenal et bases'],['reports','Guerres et paix']] as const;
export function defensePage(page:string){return ['bases','missiles'].includes(page)?'equipment':['recruitment','deployments','fronts','bombardments','operations','enemy_armies'].includes(page)?'forces':page==='logistics'?'doctrine':page;}
export function defenseSection(page:string){const normalized=defensePage(page);return normalized==='doctrine'?'forces':normalized==='industry'?'equipment':normalized==='peace'?'reports':normalized;}
export function DefenseNavigation({page,change}:{page:string;change:(page:string)=>void}){return <nav className="government-tabs defense-compact-nav" aria-label="Défense">{defensePages.map(([id,title])=><button key={id} className={defenseSection(page)===id?'active':''} onClick={()=>change(id)}>{title}</button>)}</nav>;}

