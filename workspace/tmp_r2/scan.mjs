import fs from 'fs';
import path from 'path';
const dir = '从零开始的全新worldbox文档大全（也是最初的草案）';
const docs = ['01','02','03','04','05','06','07','08','09','11','12','13','15','17'];
const files = {};
for (const d of docs) {
  const f = fs.readdirSync(dir).find(x => x.startsWith(d+'-') && x.endsWith('.md') && !x.includes('fusion'));
  if (f) files[d] = fs.readFileSync(path.join(dir,f),'utf8').split(/\r?\n/);
}
const arg = process.argv[2];
const re = new RegExp(arg, 'i');
const max = Number(process.argv[3]||200);
let count=0;
for (const d of docs) {
  if(!files[d]) continue;
  files[d].forEach((line,i)=>{
    if(re.test(line)){
      count++;
      if(count<=max) console.log(d+':'+(i+1)+': '+line.trim().slice(0,220));
    }
  });
}
console.error('TOTAL '+count);
