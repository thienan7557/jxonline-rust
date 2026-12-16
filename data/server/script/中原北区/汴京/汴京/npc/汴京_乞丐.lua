-- 学“劫富济贫”技能的乞丐
-- By: Dan_Deng(2003-08-22)
-- 给钱数第一次100，第二次200，第三次400...依此类推，估计8次(12800)之后还没学到的就没什么意义了，只能怨太命苦。

function main(sel)
	UTask_world16 = GetTask(16)
	if (UTask_world16 == 255) then			-- 任务已完成
		Talk(1,"","ở hiền gặp lành!")
	else
		i = floor((2 ^ UTask_world16) * 100)
		Say("Chúc ngài mạnh khỏe, xin thương xót kẻ ăn mày nghèo hèn này! ",2,"Cho ngươi "..i.."ngân lượng./W53_pay","Những kẻ ăn no lười biếng, nhất định không ủng hộ /W53_no")
	end
end;

function W53_pay()
	UTask_world16 = GetTask(16)
	i = floor((2 ^ UTask_world16) * 100)
	if (GetCash() >= i) then
		Pay(i)
		if (random(0,99) < 20) then			-- 20%机率学到“劫富济贫”技能
			Talk(3,"W53_prise","Đa tạ lòng tốt, có muốn học một vài trò chơi vui không? ","Trò gì vui? ","Đúng là như thế. Vậy. ")
		else
			SetTask(16,UTask_world16 + 1)
		end
	else
		Talk(1,"","Bây giờ ta không có tiền lẻ!")
	end
end;

function W53_no()
	Talk(1,"","Người không có tấm lòng! Bồ Tát sẽ không phù hợp.")
end;

function W53_prise()
	AddNote("Bố thí cho người ăn mày, học được kỹ năng 'Kiếp Phú Tế Bần' ")
	Msg2Player("Bố thí cho người ăn mày, học được kỹ năng 'Kiếp Phú Tế Bần' ")
	if (HaveMagic(400) == -1) then		-- 必须没有技能的才给技能
		AddMagic(400,1)
	end
	SetTask(16,255)
end;
