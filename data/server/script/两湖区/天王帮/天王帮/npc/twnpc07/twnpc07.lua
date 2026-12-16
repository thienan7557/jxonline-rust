--description: 天王帮水生
--author: yuanlan	
--date: 2003/4/28
-- Update: Dan_Deng(2003-08-16)

function main()
	UTask_tw = GetTask(3)
	if (UTask_tw == 40*256+50) then
		UTask_tw40sub = GetTask(14)
		if (UTask_tw40sub == 1) then
			Talk(3, "", "Ta thích nhất là ăn trứng luộc, nhưng vì nhà nghèo, không thể mua trứng được", "Tiểu bằng hữu! Ngươi giúp ta đào giun ta sẽ cho ngươi trứng luộc, được không?", "Được! Nhớ phải giữ lời hứa nhé!")
			AddNote("Đồng ý cho Thuỷ Sinh mấy quả trứng, đổi lại Thuỷ Sinh giúp đào trùng ")
			Msg2Player("Đồng ý cho Thuỷ Sinh mấy quả trứng, đổi lại Thuỷ Sinh giúp đào trùng ")
			SetTask(14, 3)
		elseif (UTask_tw40sub == 7) and (HaveItem(149) == 1) then	-- 子任务完成
			Talk(3, "", "Ta đã đào được giun rồi, có thể cho ta trứng được chưa?", "Tiểu bằng hữu! 3 quả trứng cho ngươi này!", "Cảm ơn đại ca! Trong đây có năm con giun đệ đào được!")
			DelItem(149)
			AddEventItem(150)
			Msg2Player("Nhận được năm con giun đất ")
			SetTask(14, 9)
			AddNote("Cho Thuỷ Sinh trứng, lấy được 5 con trùng ")
		elseif (UTask_tw40sub == 0) then
			Talk(1, "", "Ta thích nhất là ăn trứng luộc, nhưng vì nhà nghèo, không thể mua trứng được")
		elseif (UTask_tw40sub == 9) and (HaveItem(150) == 0) then
			AddEventItem(150)
			Talk(2,"","Tiểu bằng hữu! Ta không cẩn thận nên đã làm mất những con giun rồi, ngươi có thể giúp ta đào lại mấy con được không?","Cũng may, đệ rảnh rỗi nên đã đào thêm được 5 con, tặng cho huynh!")
		elseif (UTask_tw40sub >= 9) then
			Talk(1, "", "Cảm ơn huynh đã tặng trứng")
		else
			Talk(1,"","Trong này có mấy con giun ta vừa đào được. Huynh có thể tặng ta mấy quả trứng đó không?")
		end
	else
		if (random(0,1) == 0) then
			Talk(1,"","Sau này đệ lớn lên cũng muốn giống Dương thúc thúc, Vương bá bá. Các vị đều là những đại anh hùng được mọi người kính trọng")
		else
			Talk(1,"","Hôm qua đệ có đi cầu xin Dương thúc thúc dạy võ công cho đệ, nhưng thúc ấy không đồng ý, nói là đệ còn quá nhỏ, đệ không biết khi nào đệ mới có thể lớn được chứ ")
		end
	end
end;
