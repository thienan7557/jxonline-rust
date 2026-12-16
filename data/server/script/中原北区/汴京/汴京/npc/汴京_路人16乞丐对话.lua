--description: 中原北区 汴京府 路人16乞丐对话 天忍教出师任务
--author: yuanlan	
--date: 2003/5/19
-- Update: Dan_Deng(2003-08-14)

function main(sel)
	UTask_tr = GetTask(4)
	Uworld38 = GetByte(GetTask(38),2)
	if (UTask_tr == 60*256+20) then
		UTask_trsub60 = GetByte(GetTask(28),4)
		if (UTask_trsub60 == 0) then 
			DelItem(131)			--处理重接任务后，玩家捡起任务道具的情况
			Say("Xin cho chút tiền lẻ! ", 2, "Cho /yes1", "Không cho! /no")
		elseif (UTask_trsub60 == 2) then 
			Say("Xin cho chút tiền lẻ! ", 2, "Cho /yes2", "Không cho! /no")
		elseif (UTask_trsub60 == 4) then 
			Say("Xin cho chút tiền lẻ! ", 2, "Cho /yes3", "Không cho! /no")
		elseif (UTask_trsub60 == 10) then
			if (HaveItem(131) == 0) then
				AddEventItem(131)
				Talk(1,"","Thanh kiếm này mặc dù không đáng tiền, nhưng cũng là một chút tâm ý của ta, xin đừng chối từ!")
			else
				Talk(1,"","Xứng đáng là bạn tốt! Được! Ta nhận ngươi là hảo huynh đệ!")
			end
		end
	elseif (Uworld38 == 10) then		-- 少林入门任务进行中
		if ((HaveItem(121) == 1) and (HaveItem(122) == 1) and (HaveItem(218) == 1)) then		-- 赤铜矿、广藿香、坚晶石
			Say("Chỉ cần cho ta ba món gì không đáng giá trên người của ngươi cũng được",2,"Cho ngươi /SLenroll_S4_yes","Chỉ là giả dối mà thôi. Kiên quyết không cho /no")
		else
			Talk(1,"","Vị hiệp kkách này! Tiền đồ rộng thênh thang! Xin bố thí cho kẻ hèn ít bạc lẻ!")
		end
	elseif ((Uworld38 == 20) and (HaveItem(219) == 0)) then		--任务中，证明书信丢了
		Talk(2,"","Té ra ngươi cũng chả khá hơn ta chút nào!","Không sao! Ta viết lại cho ngươi bức thư là được.")
		AddEventItem(219)
	elseif (UTask_tr > 60*256+20) then
		Talk(1,"","Xứng đáng là bạn tốt! Được! Ta nhận ngươi là hảo huynh đệ!")
	else
		Talk(1,"","Vị thiếu hiệp này, hãy phát huy tinh thần hiệp nghĩa vô tư đi! Thật đáng thương cho Khiếu hóa tử ta! Cho ta xin mười mấy vạn lượng đi!")
--		Talk(1,"","乞丐：大侠，有酒吗？求你赏我一口酒喝吧！我可以没饭吃，可不能没酒喝啊。")
	end
end;

function SLenroll_S4_yes()
	Talk(1,"","Xứng đáng là bạn tốt! Được! Ta nhận ngươi là hảo huynh đệ!")
	DelItem(121)
	DelItem(122)
	DelItem(218)
	AddEventItem(219)
	Uworld38 = SetByte(GetTask(38),2,20)
	SetTask(38,Uworld38)
	Msg2Player("Nhận được một bức thư từ tay ăn mày. ")
	AddNote("Nhận được một bức thư từ tay ăn mày. ")
end;

function yes1()
	if (GetCash() >= 10) then
		Pay(10)
		Talk(1,"","Chỉ bấy nhiêu thôi à? Hừ! Sao keo kiệt vậy! ")
		SetTask(28, SetByte(GetTask(28),4,2))
	else
		Talk(1,"","Xin lỗi! Ta không đem đủ tiền.")
	end
end;

function yes2()
	if (GetCash() >= 50) then
		Pay(50)
		Talk(1,"","Hừ! Đừng tưởng ta là ăn mày thì dễ xem thường nha! ")
		SetTask(28, SetByte(GetTask(28),4,4))
	else
		Talk(1,"","Ta không có tiền!.")
	end
end;

function yes3()
	if (GetCash() >= 100) then
		Pay(100)
		Talk(1,"","Ta tặng ngươi thanh kiếm này, gọi là chút lòng thành ý! Xin đừng từ chối!")
		AddEventItem(131)
		Msg2Player("Nhận được thanh kiếm: Diệt Hồn ")
		SetTask(28, SetByte(GetTask(28),4,10))
		AddNote("Gặp được ăn mày trước cửa Tướng quốc tự ở Biện Kinh, bố thí liên tiếp 3 lần, nhận đượ thanh kiếm Diệt Hồn ")
	else
		Talk(1,"","Ta thật lực bất tòng tâm! ")
	end
end;

function no()
	Talk(1,"","Trên đời này người thấy lợi quên nghĩa nhiều quá! ")
end;
