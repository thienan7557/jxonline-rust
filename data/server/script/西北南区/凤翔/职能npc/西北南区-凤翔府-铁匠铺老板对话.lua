--西北南区 凤翔府 铁匠铺老板对话

Include("\\script\\global\\global_tiejiang.lua")

TIEJIANG_DIALOG = "<dec><npc>Muốn mua loại vũ khí nào? Xin mời xem và chọn tự nhiên."
function main(sel)
	tiejiang_city(TIEJIANG_DIALOG);
end;


function yes()
	Sale(19);  			--弹出交易框
end;

