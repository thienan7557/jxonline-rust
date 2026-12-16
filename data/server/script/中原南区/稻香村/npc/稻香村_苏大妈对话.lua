--description: 新手村_苏大妈
--author: wangzg	
--date: 2003/7/22
--71	UTask_world43
--update 2003/7/28 yuanlan
--Update: Dan_Deng(2003-08-07)

function main()
	UTask_world43=GetTask(71)
	if ((UTask_world43==0) and (GetLevel() >= 3)) then		-- 加入等级限制
		Talk(2, "select", "Hừ! Đứa con ngỗ nghịch của ta, ngươi muốn ta phải thế nào?","Có chuyện gì vậy?")
	elseif (UTask_world43==2) then
		Talk(2, "", "Ta đã khuyên Tô đệ cố gắng học hành, người không nên lo lắng.", "Tốt quá! Lão thân không biết lấy gì để cảm ơn, đây là Kim Sáng Dược, ngươi nhận đi!")
		AddItem(1,0,0,1,0,0,0)
		AddItem(1,0,0,1,0,0,0)
		AddItem(1,0,0,1,0,0,0)
		SetTask(71,4)
		AddNote("Nói với Tô Đại Ma, đã thuyết phục thành công Tô Trung ở nhà, nhiệm vụ hoàn thành. ")
		Msg2Player("Nói với Tô Đại Ma, đã thuyết phục thành công Tô Trung ở nhà, nhiệm vụ hoàn thành. ")
		Msg2Player("Có 3 bao Kim Sáng dược. ")
		AddRepute(6)
		Msg2Player("Thanh thế giang hồ của bạn được gia tăng 6 điểm. ")
	elseif (UTask_world43==3) then
		Talk(2, "", "Đại Ma! Ta biết Tô Trung có chí khí, huynh ấy muốn giết địch trên chiến trường, nam nhi chí tại bốn phương. Hãy để huynh ấy làm theo lý tưởng của mình.", "Ôi, con đã lớn ta không thể giữ được! Nó có chí lớn, ta làm mẹ cũng không thể ngăn cản, cám ơn ngươi đã giúp ta hiểu nó, Kim Sáng Dược này ngươi lấy đi!")
		Msg2Player("Có 3 bao Kim Sáng dược. ")
		AddItem(1,0,0,1,0,0,0)
		AddItem(1,0,0,1,0,0,0)
		AddItem(1,0,0,1,0,0,0)
		SetTask(71,5)
		AddNote("Giúp Tô Đại Ma lý giải sự lựa chọn của Tô Trung, hoàn thành nhiệm vụ. ")
		Msg2Player("Giúp Tô Đại Ma lý giải sự lựa chọn của Tô Trung, hoàn thành nhiệm vụ. ")
		Msg2Player("Có 3 bao Kim Sáng dược. ")
		AddRepute(4)
		Msg2Player("Thanh thế giang hồ của bạn đã tăng lên 4 điểm. ")
	else	
		Say("Mấy năm nay hai mẹ con ta vất vả sống qua ngày. Cứ nghĩ đến Tướng công đã tử trận là ta chỉ muốn khóc! Hy vọng con ta được bình an vô sự!", 0)	
	end
end;

function select()
Say("Nó vốn là đứa nghiêm túc miệt mài đèn sách,gần đây lại muốn tòng quân giết giặc, rốt cuộc không biết nó nghĩ gì nữa?", 2, "Ta giúp bà đi hỏi nó /yes", "Việc này ta cũng không biết /no")
end

function yes()
SetTask(71,1)
AddNote("Nhận nhiệm vụ: Giúp Tô Đại Ma tìm hiểu suy nghĩ của con trai. ")
Msg2Player("Nhận nhiệm vụ: Giúp Tô Đại Ma tìm hiểu suy nghĩ của con trai. ")
end 

function no()
end
