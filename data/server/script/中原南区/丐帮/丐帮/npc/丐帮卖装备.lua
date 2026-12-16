--丐帮 卖装备的弟子对话

function main(sel)
	Uworld30 = GetByte(GetTask(30),2)
	if (GetFaction() == "丐帮") or (Uworld30 == 127) then
		Say("Thân là đệ tử Cái Bang, cần phải gian khổ rèn luyện để bảo vệ chính nghĩa", 2, "Giao dịch/yes", "Không giao dịch/no")
	else
		Talk(1,"","Bang chủ có lệnh: trang bị của bổn môn không được bán cho người ngoài")
	end
end;

function yes()
Sale(73)
end;

function no()
end;
