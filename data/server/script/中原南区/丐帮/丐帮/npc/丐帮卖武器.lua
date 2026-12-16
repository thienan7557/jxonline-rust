--丐帮 卖兵器的弟子对话
-- Update: Dan_Deng(2003-08-21) 加入卖道具只卖给本帮

function main(sel)
	Uworld30 = GetByte(GetTask(30),2)
	if (GetFaction() == "丐帮") or (Uworld30 == 127) then
		Say("Đả cẩu Bổng của bổn bang đã vang danh thiên hạ. Tất cả các loại binh khí côn, roi, dây… ở dây đều có đầy đủ cả ", 2, "Giao dịch/yes", "Không giao dịch/no")
	else
		Talk(1,"","Bang chủ có lệnh: Binh khí của bổn môn không được bán cho người ngoài")
	end
end;

function yes()
	Sale(72)
end;

function no()
end;
