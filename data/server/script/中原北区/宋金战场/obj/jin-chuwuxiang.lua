--中原北区 宋金战场 金方储物箱
-- lixin 2004-10-13

function main(sel)
if (GetCurCamp() == 2) then    --判断如果属于金方阵营
	OpenBox();		--弹出储物箱物品框和玩家物品框，以便于玩家进行物品和金钱的存取
else
	Talk(1,"","Bọn Nam man to gan, ngông cuồng muốn chiếm rương đồ của người Kim ta, thật là nằm mơ giữa ban ngày. ")
end;
end;