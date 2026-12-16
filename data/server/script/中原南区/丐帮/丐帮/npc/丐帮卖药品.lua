--丐帮 卖药的弟子对话
-- Update: Dan_Deng(2003-08-21) 加入卖道具只卖给本帮

function main(sel)
	Uworld30 = GetByte(GetTask(30),2)
	if (GetFaction() == "丐帮") or (Uworld30 == 127) then
		Say("Tất cả các dược phẩm ổ đây đều do huynh đệ cái bang tự bào chế cả ", 2, "Giao dịch/yes", "Không giao dịch/no")
	else
		Talk(1,"","Bang chủ có lệnh: Dược phẩm của bổn môn không được bán cho người ngoài")
	end
end;

function yes()
	Sale(74)
end;

function no()
end;
