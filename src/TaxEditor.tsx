import {useState} from 'react';
import {Plus,Trash2} from 'lucide-react';
import {decimal,money,type Accounts,type CustomTax,type EconomicPolicy} from './economy';
import {PolicySlider as RateControl} from './PolicySlider';

export const taxBases = [
  {id:'consumption',name:'Consommation',share:55},
  {id:'income',name:'Revenus',share:50},
  {id:'profits',name:'Bénéfices des entreprises',share:18},
  {id:'property',name:'Patrimoine immobilier',share:280},
  {id:'gdp',name:'Activité économique (PIB)',share:100},
] as const;

export function TaxEditor({policy,change,currency,thresholds,accounts}:{policy:EconomicPolicy;change:(next:EconomicPolicy)=>void;currency:string;thresholds:number[];accounts:Accounts|null}) {
  const [name,setName]=useState('');
  const [base,setBase]=useState<CustomTax['base']>('consumption');
  const taxes=policy.custom_taxes||[];
  const symbol=currency==='EUR'?'€':'USD';
  const core=[['vat','TVA normale',40,'%'],['vat_reduced','TVA réduite',Math.min(30,policy.vat),'%'],['corporate','Impôt sur les sociétés',60,'% des bénéfices'],['payroll','Cotisations sociales',70,'% de l’assiette salariale'],['property','Fiscalité immobilière',5,'% de l’assiette'],['carbon','Fiscalité carbone',300,`${symbol} / tonne`]] as const;
  function setRate(key:typeof core[number][0],value:number) {
    change({...policy,[key]:value,...(key==='vat'?{vat_reduced:Math.min(policy.vat_reduced,value)}:{})});
  }
  function modify(id:string,patch:Partial<CustomTax>) {
    change({...policy,custom_taxes:taxes.map(t=>t.id===id?{...t,...patch}:t)});
  }
  function add() {
    if(!name.trim()||taxes.length>=12)return;
    change({...policy,custom_taxes:[...taxes,{id:crypto.randomUUID(),name:name.trim(),base,rate:1}]});
    setName('');
  }
  return <>
    <div className="economy-section-title"><h2>Projet de loi fiscale</h2><span>Les modifications restent un projet jusqu’au vote.</span></div>
    <p className="economy-note">Déplacez les curseurs ou saisissez une valeur précise. Les recettes dépendent de l’assiette, de l’activité et du recouvrement.</p>
    <div className="tax-fields">{core.map(([key,label,max,unit])=><RateControl key={key} label={label} value={policy[key]} max={max} unit={unit} step={key==='carbon'?1:0.1} change={n=>setRate(key,n)}/>)}</div>
    <h3>Impôt progressif sur le revenu</h3>
    <p className="economy-note">Chaque taux s’applique uniquement à sa tranche. Les taux restent croissants. France : barème 2025 sur les revenus 2024, pour une part, sans niches ni quotient familial. Autres pays : barème de jeu adapté au revenu par habitant.</p>
    <div className="income-brackets">{policy.income_rates.map((rate,i)=>{
      const label=i===0?`Jusqu’à ${decimal(thresholds[0],0)} ${symbol}`:i===4?`Au-delà de ${decimal(thresholds[3],0)} ${symbol}`:`De ${decimal(thresholds[i-1],0)} à ${decimal(thresholds[i],0)} ${symbol}`;
      return <RateControl key={i} label={`Tranche ${i+1} · ${label}`} value={rate} min={i>0?policy.income_rates[i-1]:0} max={i<4?policy.income_rates[i+1]:65} step={1} change={n=>change({...policy,income_rates:policy.income_rates.map((old,k)=>k===i?n:old)})}/>;
    })}</div>
    <div className="economy-section-title"><h2>Vos taxes supplémentaires</h2><span>{taxes.length} / 12 taxes</span></div>
    <p className="economy-note">Créez une taxe, choisissez son assiette puis réglez son taux. Elle s’ajoute aux impôts existants après le vote ; sa suppression prend aussi effet au prochain minuit. Assiettes de jeu : consommation 55 %, revenus 50 %, bénéfices 18 % du PIB et patrimoine immobilier 280 % du PIB. Le prélèvement supplémentaire total est limité à 20 % du PIB avant réactions économiques.</p>
    <form className="add-tax-form" onSubmit={event=>{event.preventDefault();add();}}>
      <label>Nom de la nouvelle taxe<input aria-label="Nom de la nouvelle taxe" maxLength={60} required placeholder="Ex. Contribution aux infrastructures" value={name} onChange={event=>setName(event.target.value)}/></label>
      <label>Assiette de la nouvelle taxe<select aria-label="Assiette de la nouvelle taxe" value={base} onChange={event=>setBase(event.target.value as CustomTax['base'])}>{taxBases.map(b=><option key={b.id} value={b.id}>{b.name}</option>)}</select></label>
      <button type="submit" disabled={!name.trim()||taxes.length>=12}><Plus size={15}/>Ajouter la taxe au projet</button>
    </form>
    {!taxes.length&&<p className="empty-custom-taxes">Aucune taxe personnalisée dans ce projet de loi.</p>}
    <div className="custom-tax-list">{taxes.map(tax=>{
      const source=taxBases.find(b=>b.id===tax.base)!;
      const receipt=accounts?.custom_revenues?.find(t=>t.id===tax.id);
      return <article className="custom-tax-card" key={tax.id}>
        <div className="custom-tax-heading"><label>Nom<input aria-label={`Nom de la taxe ${tax.name}`} maxLength={60} value={tax.name} onChange={event=>modify(tax.id,{name:event.target.value})}/></label><button type="button" aria-label={`Supprimer la taxe ${tax.name}`} onClick={()=>change({...policy,custom_taxes:taxes.filter(t=>t.id!==tax.id)})}><Trash2 size={16}/></button></div>
        <label className="custom-tax-base">Assiette<select aria-label={`Assiette de la taxe ${tax.name}`} value={tax.base} onChange={event=>{const next=event.target.value as CustomTax['base'];modify(tax.id,{base:next,rate:Math.min(tax.rate,next==='property'?5:30)});}}>{taxBases.map(b=><option key={b.id} value={b.id}>{b.name}</option>)}</select></label>
        <RateControl label={`Taux de ${tax.name||'la taxe'}`} value={tax.rate} max={tax.base==='property'?5:30} change={n=>modify(tax.id,{rate:n})}/>
        <div className="custom-tax-estimate"><span>{source.share} % du PIB comme assiette de référence</span><strong>{receipt?`${money(receipt.receipt,currency)} / an`:'Estimation en cours…'}</strong></div>
      </article>;
    })}</div>
  </>;
}
