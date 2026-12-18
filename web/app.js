const FALLBACK = [
  {id:1,name:"Chicken Tikka",category:"Tandoor",price:220,veg:false},
  {id:2,name:"Paneer Tikka",category:"Tandoor",price:200,veg:true},
  {id:3,name:"Tandoori Chicken (Half)",category:"Tandoor",price:250,veg:false},
  {id:4,name:"Butter Chicken",category:"Indian",price:260,veg:false},
  {id:5,name:"Paneer Butter Masala",category:"Indian",price:220,veg:true},
  {id:6,name:"Chilli Chicken",category:"Chinese",price:200,veg:false},
  {id:7,name:"Veg Hakka Noodles",category:"Chinese",price:130,veg:true},
  {id:8,name:"Mutton Biryani",category:"Biryani",price:280,veg:false},
  {id:9,name:"Chicken Biryani",category:"Biryani",price:190,veg:false},
  {id:10,name:"Butter Naan",category:"Breads",price:40,veg:true}];
let wasm = null;
try { wasm = await import("./pkg/saffron_wasm.js"); await wasm.default(); } catch (e) { console.info("WASM unavailable, using fallback", e.message); wasm = null; }
const menu = c => wasm ? JSON.parse(wasm.menu_json(c)) : FALLBACK.filter(i => c === "All" || i.category === c);
const total = ids => wasm ? wasm.order_total(ids.join(",")) : ids.reduce((s, id) => s + (FALLBACK.find(i => i.id === id)?.price ?? 0), 0);
const cats = ["All","Tandoor","Indian","Chinese","Biryani","Breads"];
let cur = "All", picks = [];
const tabs = document.getElementById("tabs"), list = document.getElementById("items"), tot = document.getElementById("total");
function render(){
  tabs.replaceChildren(...cats.map(c => { const b = document.createElement("button"); b.textContent = c; b.setAttribute("role","tab"); b.setAttribute("aria-selected", c === cur); b.onclick = () => { cur = c; render(); }; return b; }));
  list.replaceChildren(...menu(cur).map(i => { const li = document.createElement("li");
    const s = document.createElement("span"); s.innerHTML = `<span class="${i.veg?"veg":"nonveg"}">●</span> `; s.append(`${i.name} – ₹${i.price}`);
    const b = document.createElement("button"); b.textContent = "Add"; b.onclick = () => { picks.push(i.id); upd(); };
    li.append(s, b); return li; }));
  upd();
}
function upd(){ tot.textContent = "₹" + total(picks); }
document.getElementById("clear").onclick = () => { picks = []; upd(); };
render();
