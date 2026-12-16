--西北南区 凤翔府 路人18嫖客对话
--西北南区 凤翔府 华山绝顶传送NPC 199,201
function main(sel)
	if(GetLevel() >= 60)then
		Say("Nhìn qua là biết ngươi là tuyệt thế đại hiệp. Có phải định đến đỉnh Hoa Sơn tỷ võ phải không? Chỉ cần bỏ ra 500 lượng, ta sẽ đưa ngươi đến tận nơi!",2,"Thú vị đấy, đi xem thử! /yes","Không quan tâm, không muốn đi. /no")
	else
		Say("Đỉnh Hoa Sơn phía đông có mấy tên cứ suốt ngày chém giết,tranh giành thiên hạ đệ nhất gì đó. Bọn ta đưa các ngươi đến đó, thật cũng chẳng phải là chuyện hay!",0)
	end
end;

function yes()
	if(GetCash() >= 500)then
		Pay(500);
		NewWorld(2, 2600, 3600);		
	else
		Say("500 lượng mà cũng không có làm sao đi?",0)
	end
end;

function no()
	Say("Lúc xuống núi nhớ tìm Dư Võ này nhé!",0)
end;