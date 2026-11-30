import os

dirs = os.listdir(os.getcwd())

for dir in dirs:
    # organizing sub labs
    # if len(dir) > 2:
    #     if dir[0] == 'L' and dir[2] == 'L':
    #         try:
    #             os.mkdir("L"+dir[1])       
    #         except FileExistsError:
    #             pass
    #         lab_num = dir[5]
    #         os.rename(dir, "L"+ dir[1] + "/"+ "q" + lab_num)
    
    # add 0s to make files appear in the correct order
    if dir[0] == 'L':
        if len(dir) == 2:
            lab_num = dir[1]
            os.rename(dir, "L00"+lab_num)
        else:
            lab_num = dir[2]
            os.rename(dir, "L01"+lab_num)
            


