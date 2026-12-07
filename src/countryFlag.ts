const alpha2:Record<string,string>={
  FRA:'FR',USA:'US',CAN:'CA',GBR:'GB',DEU:'DE',ITA:'IT',ESP:'ES',PRT:'PT',BEL:'BE',NLD:'NL',LUX:'LU',CHE:'CH',AUT:'AT',IRL:'IE',ISL:'IS',NOR:'NO',SWE:'SE',FIN:'FI',DNK:'DK',POL:'PL',CZE:'CZ',SVK:'SK',HUN:'HU',ROU:'RO',BGR:'BG',GRC:'GR',HRV:'HR',SVN:'SI',SRB:'RS',UKR:'UA',BLR:'BY',RUS:'RU',TUR:'TR',GEO:'GE',ARM:'AM',AZE:'AZ',MAR:'MA',DZA:'DZ',TUN:'TN',EGY:'EG',ZAF:'ZA',NGA:'NG',GHA:'GH',KEN:'KE',ETH:'ET',COD:'CD',SEN:'SN',CIV:'CI',CHN:'CN',JPN:'JP',KOR:'KR',PRK:'KP',IND:'IN',PAK:'PK',BGD:'BD',LKA:'LK',NPL:'NP',THA:'TH',VNM:'VN',IDN:'ID',MYS:'MY',SGP:'SG',PHL:'PH',AUS:'AU',NZL:'NZ',BRA:'BR',ARG:'AR',CHL:'CL',COL:'CO',PER:'PE',MEX:'MX',CUB:'CU',VEN:'VE',SAU:'SA',IRN:'IR',IRQ:'IQ',ISR:'IL',JOR:'JO',LBN:'LB',SYR:'SY',ARE:'AE',QAT:'QA',KWT:'KW',OMN:'OM',AFG:'AF',URY:'UY',ECU:'EC',BOL:'BO',PRY:'PY',CRI:'CR',PAN:'PA',DOM:'DO',HTI:'HT',JAM:'JM',CYP:'CY',MLT:'MT',EST:'EE',LVA:'LV',LTU:'LT',MDA:'MD',ALB:'AL',MKD:'MK',BIH:'BA',MNE:'ME',KAZ:'KZ',UZB:'UZ',TKM:'TM',KGZ:'KG',TJK:'TJ',MNG:'MN',BHR:'BH',YEM:'YE',LBY:'LY',SDN:'SD',SSD:'SS',UGA:'UG',TZA:'TZ',RWA:'RW',BDI:'BI',CMR:'CM',AGO:'AO',MOZ:'MZ',ZMB:'ZM',ZWE:'ZW',NAM:'NA',BWA:'BW',MDG:'MG',MUS:'MU',SYC:'SC',FJI:'FJ',PNG:'PG',LAO:'LA',MMR:'MM',BRN:'BN',BTN:'BT',MDV:'MV',TLS:'TL',GTM:'GT',HND:'HN',SLV:'SV',NIC:'NI',BHS:'BS',BRB:'BB',TTO:'TT',ATG:'AG',GRD:'GD',LCA:'LC',VCT:'VC',DMA:'DM',KNA:'KN',BLZ:'BZ',GUY:'GY',SUR:'SR',TCD:'TD',NER:'NE',MLI:'ML',BFA:'BF',BEN:'BJ',TGO:'TG',GIN:'GN',GNB:'GW',SLE:'SL',LBR:'LR',GAB:'GA',GNQ:'GQ',COG:'CG',CAF:'CF',ERI:'ER',DJI:'DJ',SOM:'SO',ESH:'EH',SWZ:'SZ',LSO:'LS',MWI:'MW',CPV:'CV',COM:'KM',STP:'ST',FSM:'FM',MHL:'MH',PLW:'PW',NRU:'NR',KIR:'KI',TON:'TO',WSM:'WS',VUT:'VU',SLB:'SB',TUV:'TV',HKG:'HK',MAC:'MO',TWN:'TW',PSE:'PS',XKX:'XK',VAT:'VA',AND:'AD',MCO:'MC',SMR:'SM',LIE:'LI',ALA:'AX'
};

export const countryAlpha2=(code:string)=>alpha2[code.toUpperCase()]||'';

export function countryFlag(code:string):string {
  const region=alpha2[code.toUpperCase()];
  if(!region)return '';
  return String.fromCodePoint(...[...region].map(letter=>0x1f1e6+letter.charCodeAt(0)-65));
}
