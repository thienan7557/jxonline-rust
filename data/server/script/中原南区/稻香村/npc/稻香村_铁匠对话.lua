--中原南区 稻香村 铁匠对话

Include("\\script\\global\\global_tiejiang.lua")

TIEJIANG_DIALOG = "<dec><npc>Ta đánh rơi ra rất nhiều loại vũ khí vừa ý!"

function main(sel)
	tiejiang_village();
end;


function yes()
Sale(89);  			--弹出交易框
end;
