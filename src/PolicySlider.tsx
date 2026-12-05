import type {CSSProperties} from 'react';
import {decimal} from './economy';

// Curseur unique de l’interface : piste remplie via --fill, saisie précise arrondie à la précision du pas.
export function PolicySlider({label,value,max,min=0,step=0.1,unit='%',disabled=false,change}:{label:string;value:number;max:number;min?:number;step?:number;unit?:string;disabled?:boolean;change:(n:number)=>void}) {
  const precision=step>=1?0:Math.min(3,Math.ceil(-Math.log10(step)));
  function update(raw:string) {
    const number=Number(raw);
    if(Number.isFinite(number))change(Number(Math.min(max,Math.max(min,number)).toFixed(precision)));
  }
  const filled=max===min?0:Math.min(100,Math.max(0,(value-min)/(max-min)*100));
  return <div className="tax-rate-control policy-slider">
    <div className="tax-rate-heading"><span>{label}</span><strong>{decimal(value,precision)} <small>{unit}</small></strong></div>
    <input aria-label={label} disabled={disabled} type="range" min={min} max={max} step={step} value={value} style={{'--fill':`${filled}%`} as CSSProperties} onChange={event=>update(event.target.value)}/>
    <div className="tax-rate-limits"><span>{decimal(min,precision)} – {decimal(max,precision)} {unit}</span><label><span>Valeur précise</span><input aria-label={`${label} : valeur précise`} disabled={disabled} type="number" min={min} max={max} step={step} value={value} onChange={event=>update(event.target.value)}/></label></div>
  </div>;
}
