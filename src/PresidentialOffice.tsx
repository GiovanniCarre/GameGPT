import './office.css';

/**
 * Décor des sous-écrans de l’écran titre : un bureau présidentiel doré, de nuit.
 * Derrière son bureau, le chef de l’État lit, signe, range ses parapheurs et lève
 * parfois les yeux. Tout est dessiné en SVG et animé en CSS (aucune image à charger).
 */
const windows=[[1000,512,14,30],[1022,520,10,22],[1046,505,16,38],[1070,522,12,20],[1094,498,18,46],[1124,515,12,30],[1146,470,22,74],[1180,508,14,36],[1206,490,16,54],[1236,514,12,30],[1262,500,18,44],[1292,518,12,26],[1314,494,16,50],[1342,512,14,32]];
const lights=windows.flatMap(([x,y,w,h],i)=>Array.from({length:Math.floor(h/9)},(_,k)=>({x:x+3+(k%2)*(w-9),y:y+5+k*8})));

export function PresidentialOffice(){
  return <div className="office" aria-hidden="true">
    <svg viewBox="0 0 1600 900" preserveAspectRatio="xMidYMid slice">
      <defs>
        <linearGradient id="of-wall" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stopColor="#14223b"/><stop offset="1" stopColor="#0b1322"/></linearGradient>
        <linearGradient id="of-gold" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stopColor="#f2d88f"/><stop offset=".5" stopColor="#c49a46"/><stop offset="1" stopColor="#8a6424"/></linearGradient>
        <linearGradient id="of-gold-h" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stopColor="#8a6424"/><stop offset=".5" stopColor="#f2d88f"/><stop offset="1" stopColor="#8a6424"/></linearGradient>
        <linearGradient id="of-sky" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stopColor="#060d22"/><stop offset=".7" stopColor="#14284d"/><stop offset="1" stopColor="#2c4673"/></linearGradient>
        <linearGradient id="of-curtain" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stopColor="#2a0910"/><stop offset=".18" stopColor="#5c1726"/><stop offset=".32" stopColor="#3a0e18"/><stop offset=".5" stopColor="#64192a"/><stop offset=".68" stopColor="#3a0e18"/><stop offset=".84" stopColor="#5c1726"/><stop offset="1" stopColor="#2a0910"/></linearGradient>
        <linearGradient id="of-wood" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stopColor="#3b2213"/><stop offset="1" stopColor="#170b05"/></linearGradient>
        <linearGradient id="of-top" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stopColor="#4a2c18"/><stop offset="1" stopColor="#2b170b"/></linearGradient>
        <linearGradient id="of-suit" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stopColor="#0c1220"/><stop offset=".7" stopColor="#151f33"/><stop offset="1" stopColor="#25344f"/></linearGradient>
        <linearGradient id="of-chair" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stopColor="#1a0b0b"/><stop offset=".5" stopColor="#3a1714"/><stop offset="1" stopColor="#1a0b0b"/></linearGradient>
        <linearGradient id="of-flag" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stopColor="#1d3566"/><stop offset="1" stopColor="#0e1c3b"/></linearGradient>
        <radialGradient id="of-lamp-glow"><stop offset="0" stopColor="#ffd88a" stopOpacity=".55"/><stop offset=".4" stopColor="#ffb54a" stopOpacity=".18"/><stop offset="1" stopColor="#ffb54a" stopOpacity="0"/></radialGradient>
        <radialGradient id="of-candle"><stop offset="0" stopColor="#fff2c8" stopOpacity=".95"/><stop offset=".3" stopColor="#ffcf6a" stopOpacity=".35"/><stop offset="1" stopColor="#ffb040" stopOpacity="0"/></radialGradient>
        <radialGradient id="of-moon"><stop offset="0" stopColor="#f6efd9" stopOpacity=".5"/><stop offset="1" stopColor="#f6efd9" stopOpacity="0"/></radialGradient>
        <radialGradient id="of-vignette" cx=".62" cy=".5" r=".75"><stop offset=".45" stopColor="#000" stopOpacity="0"/><stop offset="1" stopColor="#000" stopOpacity=".75"/></radialGradient>
        <linearGradient id="of-beam" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stopColor="#9fc0ff" stopOpacity=".1"/><stop offset="1" stopColor="#9fc0ff" stopOpacity="0"/></linearGradient>
        <clipPath id="of-window"><path d="M965 600 V290 A205 205 0 0 1 1375 290 V600 Z"/></clipPath>
      </defs>

      {/* Mur, boiseries et pilastres */}
      <rect width="1600" height="900" fill="url(#of-wall)"/>
      {[0,200,400,600].map(x=><rect key={x} x={x+40} y="150" width="130" height="330" rx="4" fill="none" stroke="#c49a46" strokeOpacity=".18" strokeWidth="2"/>)}
      <rect y="560" width="1600" height="200" fill="#0d1729"/>
      <rect y="556" width="1600" height="8" fill="url(#of-gold)"/>
      {Array.from({length:8},(_,i)=><rect key={i} x={i*200+30} y="590" width="140" height="140" rx="3" fill="#0f1b30" stroke="#c49a46" strokeOpacity=".35" strokeWidth="2"/>)}
      {[790,1550].map(x=><g key={x}><rect x={x-24} y="0" width="48" height="760" fill="#111d33"/><rect x={x-24} y="0" width="4" height="760" fill="url(#of-gold)" opacity=".6"/><rect x={x+20} y="0" width="4" height="760" fill="url(#of-gold)" opacity=".6"/><rect x={x-32} y="120" width="64" height="14" fill="url(#of-gold)"/></g>)}

      {/* Fenêtre : ciel de nuit, lune, ville qui scintille */}
      <g clipPath="url(#of-window)">
        <rect x="960" y="80" width="420" height="530" fill="url(#of-sky)"/>
        {Array.from({length:26},(_,i)=><circle key={i} className="of-star" cx={975+(i*67)%395} cy={110+(i*41)%300} r={i%4?0.9:1.4}/>)}
        <circle cx="1075" cy="225" r="70" fill="url(#of-moon)"/>
        <circle cx="1075" cy="225" r="20" fill="#f3ead2"/>
        <path d="M965 600 V540 Q1010 532 1040 540 V512 H1060 V530 Q1110 470 1160 530 V500 H1176 V470 L1184 455 L1192 470 V500 H1210 V530 Q1260 500 1290 522 V505 H1310 V530 Q1340 525 1375 540 V600 Z" fill="#0c1424" opacity=".8"/>
        {windows.map(([x,y,w,h],i)=><rect key={i} x={x} y={y+30} width={w} height={h} fill="#0a1120"/>)}
        {lights.map((l,i)=><rect key={i} className="of-light" x={l.x} y={l.y+30} width="3" height="3"/>)}
      </g>
      <path d="M965 600 V290 A205 205 0 0 1 1375 290 V600" fill="none" stroke="url(#of-gold)" strokeWidth="12"/>
      <g stroke="#b8923f" strokeWidth="5" opacity=".9"><path d="M1102 600 V110 M1238 600 V110 M965 400 H1375 M965 500 H1375"/><path d="M1170 85 V290 M1170 290 L1032 145 M1170 290 L1308 145" fill="none"/></g>
      <rect x="950" y="598" width="440" height="14" fill="url(#of-gold)"/>
      <path d="M965 612 L760 900 H1580 L1375 612 Z" fill="url(#of-beam)"/>

      {/* Rideaux et lambrequin */}
      <path className="of-curtain left" d="M880 140 H1000 C995 260 985 360 1000 430 C975 470 965 560 980 760 H860 C875 560 870 440 900 420 C870 360 880 240 880 140 Z" fill="url(#of-curtain)"/>
      <path className="of-curtain right" d="M1460 140 H1340 C1345 260 1355 360 1340 430 C1365 470 1375 560 1360 760 H1480 C1465 560 1470 440 1440 420 C1470 360 1460 240 1460 140 Z" fill="url(#of-curtain)"/>
      <path d="M905 420 C925 430 975 432 995 425" stroke="url(#of-gold-h)" strokeWidth="7" fill="none" strokeLinecap="round"/><circle cx="998" cy="425" r="9" fill="url(#of-gold)"/>
      <path d="M1435 420 C1415 430 1365 432 1345 425" stroke="url(#of-gold-h)" strokeWidth="7" fill="none" strokeLinecap="round"/><circle cx="1342" cy="425" r="9" fill="url(#of-gold)"/>
      <path d="M860 110 H1480 V150 Q1440 185 1400 150 Q1360 185 1320 150 Q1280 185 1240 150 Q1200 185 1160 150 Q1120 185 1080 150 Q1040 185 1000 150 Q960 185 920 150 Q890 180 860 150 Z" fill="#4a1220"/>
      <path d="M860 150 Q890 180 920 150 Q960 185 1000 150 Q1040 185 1080 150 Q1120 185 1160 150 Q1200 185 1240 150 Q1280 185 1320 150 Q1360 185 1400 150 Q1440 185 1480 150" fill="none" stroke="url(#of-gold-h)" strokeWidth="4"/>
      <rect x="850" y="100" width="640" height="14" fill="url(#of-gold)"/>

      {/* Lustre */}
      <g className="of-chandelier">
        <rect x="1168" y="0" width="4" height="38" fill="#8a6424"/>
        <path d="M1110 62 Q1170 100 1230 62 M1080 55 Q1170 120 1260 55" fill="none" stroke="url(#of-gold-h)" strokeWidth="4"/>
        <ellipse cx="1170" cy="70" rx="16" ry="24" fill="url(#of-gold)"/>
        {[1080,1110,1140,1200,1230,1260].map((x,i)=><g key={x}><rect x={x-3} y={i===0||i===5?40:47} width="6" height="12" fill="#f3ead2"/><circle className="of-candle" cx={x} cy={i===0||i===5?36:43} r="26" fill="url(#of-candle)"/></g>)}
      </g>

      {/* Drapeaux (emblème fictif) */}
      {[[905,1],[1435,-1]].map(([x,dir])=><g key={x}>
        <rect x={x-3} y="250" width="6" height="510" fill="url(#of-gold)"/><circle cx={x} cy="246" r="9" fill="url(#of-gold)"/>
        <path className={`of-flag ${dir>0?'l':'r'}`} d={dir>0?`M${x+3} 262 C${x+40} 300 ${x+70} 290 ${x+90} 330 L${x+80} 470 C${x+60} 440 ${x+30} 450 ${x+3} 420 Z`:`M${x-3} 262 C${x-40} 300 ${x-70} 290 ${x-90} 330 L${x-80} 470 C${x-60} 440 ${x-30} 450 ${x-3} 420 Z`} fill="url(#of-flag)"/>
        <circle cx={x+dir*46} cy="360" r="15" fill="none" stroke="#d4af37" strokeWidth="2.5"/><path d={`M${x+dir*46} 350 l3 7 h7 l-6 4 l2 7 l-6 -4 l-6 4 l2 -7 l-6 -4 h7 Z`} fill="#d4af37"/>
      </g>)}

      {/* Fauteuil et président */}
      <path d="M1080 660 V440 C1080 395 1110 375 1170 375 C1230 375 1260 395 1260 440 V660 Z" fill="url(#of-chair)"/>
      <path d="M1090 450 C1090 408 1115 390 1170 390 C1225 390 1250 408 1250 450" fill="none" stroke="#c49a46" strokeOpacity=".7" strokeWidth="2" strokeDasharray="1 7" strokeLinecap="round"/>
      <g className="of-person">
        <path d="M1098 660 C1095 590 1100 548 1126 534 C1146 524 1158 522 1170 522 C1182 522 1194 524 1214 534 C1240 548 1245 590 1242 660 Z" fill="url(#of-suit)"/>
        <path d="M1154 524 L1170 566 L1186 524 Z" fill="#e8e4da"/>
        <path d="M1166 532 L1174 532 L1177 580 L1170 590 L1163 580 Z" fill="#b8923f"/>
        <path d="M1150 524 L1162 572 L1140 546 Z M1190 524 L1178 572 L1200 546 Z" fill="#0a101c"/>
        <rect x="1160" y="500" width="20" height="26" fill="#a8785a"/>
        <g className="of-head">
          <ellipse cx="1170" cy="476" rx="29" ry="35" fill="#b98a6a"/>
          <path d="M1170 446 C1190 446 1199 458 1199 476 C1199 498 1186 510 1170 511 C1184 500 1190 488 1189 472 C1188 458 1180 450 1170 446 Z" fill="#8a5e44" opacity=".55"/>
          <path d="M1141 470 C1138 446 1152 436 1170 436 C1192 436 1203 450 1199 472 C1196 458 1186 450 1170 452 C1156 452 1145 458 1141 470 Z" fill="#2a2420"/>
          <path d="M1147 466 C1146 454 1150 444 1158 440" stroke="#8d8378" strokeWidth="3" fill="none" opacity=".6"/>
          <ellipse cx="1141" cy="480" rx="5" ry="8" fill="#a8785a"/>
          <g className="of-glasses"><rect x="1150" y="474" width="15" height="9" rx="3" fill="none" stroke="#d4af37" strokeWidth="1.6"/><rect x="1175" y="474" width="15" height="9" rx="3" fill="none" stroke="#d4af37" strokeWidth="1.6"/><path d="M1165 478 H1175" stroke="#d4af37" strokeWidth="1.4"/></g>
        </g>
        <path className="of-upper-arm left" d="M1124 538 C1108 556 1100 596 1104 634 L1126 640 C1126 606 1130 574 1140 556 Z" fill="#111a2b"/>
        <path className="of-upper-arm right" d="M1216 538 C1232 556 1240 596 1236 634 L1214 640 C1214 606 1210 574 1200 556 Z" fill="#18233a"/>
      </g>

      {/* Bureau */}
      <circle className="of-lamp-glow" cx="975" cy="610" r="230" fill="url(#of-lamp-glow)"/>
      <path d="M860 640 H1480 L1520 676 H820 Z" fill="url(#of-top)"/>
      <path d="M820 676 H1520" stroke="url(#of-gold-h)" strokeWidth="3"/>
      <g className="of-sheet-stack">{[0,1,2,3,4].map(i=><path key={i} d={`M${1300+i} ${662-i*3} L${1360+i} ${662-i*3} L${1366+i} ${672-i*3} L${1294+i} ${672-i*3} Z`} fill={i%2?'#e6dfcc':'#f1ebdb'} stroke="#cfc6b0" strokeWidth=".5"/>)}</g>
      <path className="of-sheet" d="M1132 650 L1198 650 L1206 668 L1124 668 Z" fill="#f4eee0"/>
      <path className="of-sheet next" d="M1132 650 L1198 650 L1206 668 L1124 668 Z" fill="#f4eee0"/>
      <g className="of-folder"><path d="M1235 652 L1285 652 L1290 668 L1230 668 Z" fill="#7a1d2c"/><path d="M1248 658 H1272" stroke="#d4af37" strokeWidth="1.5"/></g>
      <g className="of-forearm left">
        <path d="M1104 630 C1112 645 1130 654 1150 656 L1152 668 C1128 668 1106 660 1098 642 Z" fill="#111a2b"/>
        <path d="M1148 654 C1156 650 1166 652 1168 660 C1166 667 1156 669 1150 668 Z" fill="#b98a6a"/>
        <path className="of-pen" d="M1160 658 L1184 640" stroke="#d4af37" strokeWidth="3" strokeLinecap="round"/>
      </g>
      <g className="of-forearm right">
        <path d="M1236 630 C1230 646 1214 654 1196 658 L1194 669 C1218 668 1238 660 1244 642 Z" fill="#18233a"/>
        <path d="M1198 656 C1190 652 1180 655 1179 662 C1181 668 1190 670 1197 668 Z" fill="#b98a6a"/>
      </g>
      <rect x="840" y="678" width="660" height="190" fill="url(#of-wood)"/>
      {[860,1020,1180,1340].map(x=><rect key={x} x={x+6} y="700" width="140" height="146" rx="3" fill="none" stroke="#c49a46" strokeOpacity=".55" strokeWidth="2"/>)}
      <circle cx="1170" cy="773" r="34" fill="none" stroke="url(#of-gold)" strokeWidth="3"/><path d="M1170 752 l6 14 h15 l-12 9 l5 15 l-14 -9 l-14 9 l5 -15 l-12 -9 h15 Z" fill="url(#of-gold)"/>
      {/* Lampe de bureau, encrier, globe */}
      <g><rect x="955" y="600" width="6" height="40" fill="url(#of-gold)"/><ellipse cx="958" cy="641" rx="24" ry="6" fill="url(#of-gold)"/><path d="M918 606 C918 588 998 588 998 606 Z" fill="#1d5a3c"/><path d="M918 606 H998" stroke="url(#of-gold-h)" strokeWidth="3"/><ellipse cx="958" cy="607" rx="38" ry="4" fill="#ffe2a0" opacity=".8"/></g>
      <g><path d="M1050 650 h26 l-3 -14 h-20 Z" fill="#11161f" stroke="#c49a46" strokeWidth="1.5"/><path d="M1070 637 L1092 604" stroke="#efe6cf" strokeWidth="2"/></g>
      <g><rect x="1404" y="640" width="4" height="22" fill="url(#of-gold)"/><ellipse cx="1406" cy="663" rx="16" ry="4" fill="url(#of-gold)"/><circle cx="1406" cy="618" r="24" fill="#1d4a6e"/><path className="of-globe-lines" d="M1406 594 C1394 604 1394 632 1406 642 M1406 594 C1418 604 1418 632 1406 642 M1383 612 H1429 M1385 626 H1427" stroke="#d4af37" strokeOpacity=".7" fill="none" strokeWidth="1.2"/><path d="M1380 600 A30 30 0 0 1 1432 636" fill="none" stroke="url(#of-gold)" strokeWidth="2.5"/></g>

      {/* Sol, tapis, poussière dans le faisceau */}
      <rect y="760" width="840" height="140" fill="#150d14"/><rect x="1500" y="760" width="100" height="140" fill="#150d14"/>
      <path d="M0 800 H840 M1500 800 H1600" stroke="#c49a46" strokeOpacity=".35" strokeWidth="3"/>
      <rect width="1600" height="900" fill="url(#of-vignette)"/>
    </svg>
  </div>;
}
