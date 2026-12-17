const fs=require('fs'),path=require('path'),cp=require('child_process');
const repo='../../repos/14-space-station-14';
const files=process.argv.slice(2);
const idx=new Map();
function allFiles(root){
  const out=[];const st=fs.readdirSync(root,{withFileTypes:true});
  for(const e of st){ if(e.name==='.git'||e.name==='obj'||e.name==='bin') continue; const p=path.join(root,e.name); if(e.isDirectory()) out.push(...allFiles(p)); else out.push(p);} return out; }
const all=allFiles(repo);
for(const f of all){const b=path.basename(f); if(!idx.has(b)) idx.set(b,[]); idx.get(b).push(f);}
const lineCount=new Map();
function lc(f){ if(!lineCount.has(f)){ const s=fs.readFileSync(f,'utf8'); lineCount.set(f, s.split('\n').length);} return lineCount.get(f); }
let missing=[], badLine=[], ok=0, ambiguous=new Set();
for(const file of files){
  const s=fs.readFileSync(file,'utf8');
  const re=/([A-Za-z0-9_][A-Za-z0-9_./\\-]*\.(?:cs|csproj|yml|yaml|json|md|txt|ftl|xaml|props|targets|py|sh|slnx|jsonc)):(\d+)/g;
  let m;
  while((m=re.exec(s))){
    const rel=m[1].replace(/\\/g,'/'); const ln=+m[2];
    let full=path.resolve(repo,rel);
    if(!fs.existsSync(full)){
      const cands=(idx.get(path.basename(rel))||[]);
      if(cands.length===1) full=cands[0];
      else if(cands.length>1){ ambiguous.add(rel+' -> '+cands.map(c=>path.relative(repo,c)).join(',')); continue; }
      else { missing.push(`${file}: ${rel}:${ln}`); continue; }
    }
    if(ln<1||ln>lc(full)) badLine.push(`${file}: ${rel}:${ln} (max ${lc(full)})`);
    else ok++;
  }
}
console.log('ok anchors:',ok);
if(missing.length){ console.log('\nMISSING FILES:'); [...new Set(missing)].forEach(x=>console.log(' ',x)); }
if(badLine.length){ console.log('\nBAD LINES:'); [...new Set(badLine)].forEach(x=>console.log(' ',x)); }
if(ambiguous.size){ console.log('\nAMBIGUOUS:'); [...ambiguous].forEach(x=>console.log(' ',x)); }
