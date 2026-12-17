import fs from 'node:fs';
import path from 'node:path';
import zlib from 'node:zlib';
const A='E:/新worldbox项目调查/game-worktrees/i6-real-assets-a1-extra/assets/art';
const OUT='E:/新worldbox项目调查/参考项目/prototype/artqa-pipeline/out/realqa';
// minimal decode/encode (RGBA8)
function crc32(buf){let c=0xffffffff;for(let i=0;i<buf.length;i++){c^=buf[i];for(let k=0;k<8;k++)c=c&1?0xedb88320^(c>>>1):c>>>1;}return (c^0xffffffff)>>>0;}
function chunk(t,d){const l=Buffer.alloc(4);l.writeUInt32BE(d.length);const tb=Buffer.from(t,'ascii');const c=Buffer.alloc(4);c.writeUInt32BE(crc32(Buffer.concat([tb,d])));return Buffer.concat([l,tb,d,c]);}
function enc(w,h,rgba){const ih=Buffer.alloc(13);ih.writeUInt32BE(w,0);ih.writeUInt32BE(h,4);ih[8]=8;ih[9]=6;const raw=Buffer.alloc((w*4+1)*h);for(let y=0;y<h;y++){raw[y*(w*4+1)]=0;Buffer.from(rgba.buffer,rgba.byteOffset+y*w*4,w*4).copy(raw,y*(w*4+1)+1);}const id=zlib.deflateSync(raw,{level:9});return Buffer.concat([Buffer.from([0x89,0x50,0x4e,0x47,0x0d,0x0a,0x1a,0x0a]),chunk('IHDR',ih),chunk('IDAT',id),chunk('IEND',Buffer.alloc(0))]);}
function paeth(a,b,c){const p=a+b-c,pa=Math.abs(p-a),pb=Math.abs(p-b),pc=Math.abs(p-c);return pa<=pb&&pa<=pc?a:pb<=pc?b:c;}
function dec(buf){let off=8,w=0,h=0;const ids=[];while(off+8<=buf.length){const len=buf.readUInt32BE(off);const t=buf.toString('ascii',off+4,off+8);const d=buf.subarray(off+8,off+8+len);if(t==='IHDR'){w=d.readUInt32BE(0);h=d.readUInt32BE(4);}else if(t==='IDAT')ids.push(d);else if(t==='IEND')break;off+=12+len;}const raw=zlib.inflateSync(Buffer.concat(ids));const out=Buffer.alloc(w*h*4);let prev=Buffer.alloc(w*4);for(let y=0;y<h;y++){const f=raw[y*(w*4+1)];const row=Buffer.from(raw.subarray(y*(w*4+1)+1,(y+1)*(w*4+1)));for(let x=0;x<w*4;x++){const a=x>=4?row[x-4]:0,b=prev[x],c=x>=4?prev[x-4]:0;let v=row[x];if(f===1)v=(v+a)&255;else if(f===2)v=(v+b)&255;else if(f===3)v=(v+((a+b)>>1))&255;else if(f===4)v=(v+paeth(a,b,c))&255;row[x]=v;}row.copy(out,y*w*4);prev=row;}return {w,h,data:out};}
function newImg(w,h){return {w,h,data:Buffer.alloc(w*h*4)};}
function fill(img,x0,y0,w,h,rgb){for(let y=y0;y<y0+h;y++)for(let x=x0;x<x0+w;x++){const o=(y*img.w+x)*4;img.data[o]=rgb[0];img.data[o+1]=rgb[1];img.data[o+2]=rgb[2];img.data[o+3]=255;}}
function blit(img,src,sx,sy,sw,sh,dx,dy,scale=1){for(let y=0;y<sh*scale;y++)for(let x=0;x<sw*scale;x++){const so=((sy+Math.floor(y/scale))*src.w+(sx+Math.floor(x/scale)))*4;const a=src.data[so+3];if(!a)continue;const o=((dy+y)*img.w+(dx+x))*4;img.data[o]=src.data[so];img.data[o+1]=src.data[so+1];img.data[o+2]=src.data[so+2];img.data[o+3]=255;}}
function save(name,img){fs.writeFileSync(path.join(OUT,name),enc(img.w,img.h,img.data));}
const atlas=JSON.parse(fs.readFileSync(A+'/atlas/atlas.json','utf8'));
const pages={};
for(const p of atlas.pages) pages[p.name]=dec(fs.readFileSync(`${A}/atlas/${p.file}`));
const F=Object.fromEntries(atlas.frames.map(f=>[f.name,f]));
function sprite(name){const f=F[name];const pg=pages[atlas.pages[f.page].name];return {img:pg,f};}
function blitFrame(dst,name,dx,dy,scale=1,bg=null){const {img:pg,f}=sprite(name);const {x,y,w,h}=f.frame;for(let yy=0;yy<h*scale;yy++)for(let xx=0;xx<w*scale;xx++){const so=((y+Math.floor(yy/scale))*pg.w+(x+Math.floor(xx/scale)))*4;const a=pg.data[so+3];if(!a)continue;const o=((dy+yy)*dst.w+(dx+xx))*4;dst.data[o]=pg.data[so];dst.data[o+1]=pg.data[so+1];dst.data[o+2]=pg.data[so+2];dst.data[o+3]=255;}}

// 1) icons zoom4 on dark + 24px row on dark & light
{
 const icons=atlas.frames.filter(f=>f.group.startsWith('icons/'));
 const cell=4*12*2; // 16*4=64 cell with pad -> 76
 const cw=76, ch=76;
 const img=newImg(9*cw, 5*ch*2+100);
 fill(img,0,0,img.w,img.h,[27,21,18]);
 icons.forEach((f,i)=>{const col=i%9,row=Math.floor(i/9);blitFrame(img,f.name,col*cw+6,row*ch+6,4);});
 // 24px row (scaled x3) on dark, bottom half light
 fill(img,0,5*ch,img.w,300,[13,36,34]);
 icons.forEach((f,i)=>{const col=i%15,row=Math.floor(i/15);const {img:pg,f:fr}=sprite(f.name);const {x,y,w,h}=fr.frame;for(let yy=0;yy<24*2;yy++)for(let xx=0;xx<24*2;xx++){const sx=x+Math.floor(xx/2*16/24),sy=y+Math.floor(yy/2*16/24);const so=(sy*pg.w+sx)*4;if(!pg.data[so+3])continue;const o=((5*ch+10+row*60+yy)*img.w+(col*40+4+xx))*4;img.data[o]=pg.data[so];img.data[o+1]=pg.data[so+1];img.data[o+2]=pg.data[so+2];img.data[o+3]=255;}});
 save('icons_zoom4_dark.png',img);
}
// 2) 24px icons on light bg
{
 const icons=atlas.frames.filter(f=>f.group.startsWith('icons/'));
 const img=newImg(15*36, 3*36); fill(img,0,0,img.w,img.h,[239,224,189]);
 icons.forEach((f,i)=>{const col=i%15,row=Math.floor(i/15);const {img:pg,f:fr}=sprite(f.name);const {x,y}=fr.frame;for(let yy=0;yy<24;yy++)for(let xx=0;xx<24;xx++){const sx=x+Math.floor(xx*16/24),sy=y+Math.floor(yy*16/24);const so=(sy*pg.w+sx)*4;if(!pg.data[so+3])continue;const o=((row*36+6+yy)*img.w+(col*36+6+xx))*4;img.data[o]=pg.data[so];img.data[o+1]=pg.data[so+1];img.data[o+2]=pg.data[so+2];img.data[o+3]=255;}});
 save('icons_24px_light.png',img);
}
// 3) tile 3x3 tiling zoom3 for 16 biomes
{
 const bs=['deep_sea','ocean','shallow_sea','reef','lake','river','meadow','pine','temperate_forest','desert','beach','mountain','snow_peak','swamp','volcanic','wasteland'];
 const cell=48*3+8, img=newImg(8*cell, 2*cell); fill(img,0,0,img.w,img.h,[27,21,18]);
 bs.forEach((b,i)=>{const col=i%8,row=Math.floor(i/8);for(let ty=0;ty<3;ty++)for(let tx=0;tx<3;tx++){const v=(tx+ty*3)%4;blitFrame(img,`tile_${b}_v0${v}`,col*cell+4+tx*48,row*cell+4+ty*48,3);}});
 save('tiles_3x3_zoom3.png',img);
}
// 4) dual-grid corner overlay demo for meadow + volcanic: scatter corners on base
{
 const biomes=['meadow','volcanic']; const cell=16*10*2+8; const img=newImg(cell*2+8, cell+8); fill(img,0,0,img.w,img.h,[27,21,18]);
 biomes.forEach((b,bi)=>{const ox=4+bi*(cell+4), oy=4; for(let gy=0;gy<10;gy++)for(let gx=0;gx<10;gx++){const edge = gx===0||gy===0||gx===9||gy===9; const mask = (gx<5?1:2)|(gy<5?4:8); // corners per quadrant region
   if(!edge){blitFrame(img,`tile_${b}_v00`,ox+gx*32,oy+gy*32,2);} else {const m=(gx<5&&gy<5)?1:(gx>=5&&gy<5)?2:(gx>=5&&gy>=5)?4:8; const name=`tile_${b}_corner_${String(m).padStart(2,'0')}`; blitFrame(img,name,ox+gx*32,oy+gy*32,2);} }
 });
 save('corners_overlay_zoom2.png',img);
}
// 5) creatures zoom4 selected
{
 const names=['goblin_scout_idle_e_00','orc_grunt_idle_e_00','elf_wood_idle_e_00','lich_idle_e_00','imp_idle_e_00','deer_idle_e_00','wolf_grey_idle_e_00','bear_brown_idle_e_00','lion_idle_e_00','hare_idle_e_00','mammoth_idle_e_00','red_dragon_idle_e_00','bone_dragon_idle_e_00','kraken_idle_e_00','giant_whale_idle_e_00','treeman_idle_e_00','stone_golem_idle_e_00','grim_reaper_idle_e_00'];
 const img=newImg(4*(64*3+8), 5*(48*3+8)); fill(img,0,0,img.w,img.h,[79,154,82]);
 const list=['goblin_scout','orc_grunt','elf_wood','lich','imp','deer','wolf_grey','bear_brown','lion','hare','mammoth','red_dragon','bone_dragon','kraken','giant_whale','treeman','stone_golem','sun_god'];
 list.forEach((id,i)=>{const col=i%4,row=Math.floor(i/4);const f=F[`${id}_idle_e_00`];const cw=f.sourceSize.w*3, chh=f.sourceSize.h*3; const dx=col*(64*3+8)+4, dy=row*(48*3+8)+4; blitFrame(img,`${id}_idle_e_00`,dx+Math.floor((192-cw)/2),dy+Math.floor((144-chh)/2),3);});
 save('creatures_zoom3_grass.png',img);
}
// 6) scene mock crop 2x
{
 const sc=dec(fs.readFileSync(`${A}/preview/scene_mock_640x360.png`));
 const img=newImg(640,360); blit(img,sc,0,0,320,180,0,0,2); save('scene_mock_crop_tl_2x.png',img);
 const img2=newImg(640,360); blit(img2,sc,320,180,320,180,0,0,2); save('scene_mock_crop_br_2x.png',img2);
}
console.log('done');
