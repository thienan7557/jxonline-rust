--五毒教 卖兵器的弟子对话
-- Update: Dan_Deng(2003-08-21) 加入卖道具只卖给本帮


function main(sel)
	Uworld37 = GetByte(GetTask(37),2)
	if (GetFaction() == "五毒教") or (Uworld37 == 127) then
		Say("Bổn phái vốn không dùng sức mạnh để chiến thắng, bởi vì những vũ khí này khi biết vận dụng thì tuyệt xảo vô song ", 2, "Giao dịch/yes", "Không giao dịch/no")
	else
		Talk(1,"","Giáo chủ có lệnh: binh khí của môn phái không được bán cho người ngoài")
	end
end;

function yes()
	Sale(78)
end;

function no()
end;
