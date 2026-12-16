function default_talk()
	if (GetFightState() ~= 0) then
		SetFightState(0)
	end
	Say("Quốc có quốc pháp. Gia có gia quy!  Người hai tay dính đầy máu đi đến chân trời góc bể thì cũng không thể thoát khỏi luật pháp! ", 1, "Không hỏi nữa!/no")
end

function no()
end
